use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use glob::Pattern;
use notify::{EventKind, RecursiveMode, Watcher};

use crate::client::DroplrClient;

pub struct WatchConfig {
    pub directory: PathBuf,
    pub pattern: Option<Pattern>,
    pub copy: bool,
    pub debounce: Duration,
}

pub fn run(client: &DroplrClient, config: &WatchConfig) -> Result<()> {
    let dir = config
        .directory
        .canonicalize()
        .with_context(|| format!("Cannot access '{}'", config.directory.display()))?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_flag = Arc::clone(&shutdown);
    ctrlc::set_handler(move || {
        shutdown_flag.store(true, Ordering::Relaxed);
    })
    .context("Failed to set signal handler")?;

    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res| {
        if let Ok(event) = res {
            let _ = tx.send(event);
        }
    })
    .context("Failed to create file watcher")?;

    watcher
        .watch(&dir, RecursiveMode::NonRecursive)
        .with_context(|| format!("Failed to watch '{}'", dir.display()))?;

    eprintln!("Watching {} for new files...", dir.display());

    let mut seen: HashMap<PathBuf, Instant> = HashMap::new();
    let recv_timeout = Duration::from_millis(250);

    loop {
        if shutdown.load(Ordering::Relaxed) {
            eprintln!("Stopping watch.");
            break;
        }

        let event = match rx.recv_timeout(recv_timeout) {
            Ok(event) => event,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("File watcher disconnected unexpectedly");
            }
        };

        if !matches!(event.kind, EventKind::Create(_)) {
            continue;
        }

        for path in event.paths {
            if let Err(e) = handle_file(client, config, &mut seen, &path) {
                eprintln!("Error processing '{}': {e}", path.display());
            }
        }

        // Periodic cleanup of seen map
        if seen.len() > 1000 {
            let cutoff = Instant::now()
                .checked_sub(config.debounce * 2)
                .unwrap_or_else(Instant::now);
            seen.retain(|_, ts| *ts > cutoff);
        }
    }

    Ok(())
}

fn handle_file(
    client: &DroplrClient,
    config: &WatchConfig,
    seen: &mut HashMap<PathBuf, Instant>,
    path: &Path,
) -> Result<()> {
    // Skip directories
    if path.is_dir() {
        return Ok(());
    }

    let Some(filename) = path.file_name().and_then(|n| n.to_str()) else {
        return Ok(());
    };

    // Skip dotfiles
    if filename.starts_with('.') {
        return Ok(());
    }

    // Debounce: skip if we've seen this path within the debounce window
    let now = Instant::now();
    if let Some(last) = seen.get(path) {
        if now.duration_since(*last) < config.debounce {
            return Ok(());
        }
    }
    seen.insert(path.to_path_buf(), now);

    // Apply glob pattern filter
    if let Some(ref pat) = config.pattern {
        if !pat.matches(filename) {
            return Ok(());
        }
    }

    // Wait for the file to be fully written
    wait_for_stable(path)?;

    let resp = client.upload(path, filename)?;
    println!("{}", resp.shortlink);

    if config.copy {
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(&resp.shortlink)) {
            Ok(()) => eprintln!("Copied to clipboard."),
            Err(e) => eprintln!("Clipboard error: {e}"),
        }
    }

    Ok(())
}

fn wait_for_stable(path: &Path) -> Result<()> {
    let poll_interval = Duration::from_millis(100);
    let mut stable_count = 0u32;
    let mut last_size: Option<u64> = None;

    loop {
        let meta =
            std::fs::metadata(path).with_context(|| format!("Cannot stat '{}'", path.display()))?;
        let size = meta.len();

        if Some(size) == last_size {
            stable_count += 1;
            if stable_count >= 3 {
                return Ok(());
            }
        } else {
            stable_count = 0;
        }

        last_size = Some(size);
        std::thread::sleep(poll_interval);
    }
}
