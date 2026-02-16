mod cli;
mod client;
mod config;
mod types;
mod watch;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, Read};
use std::path::Path;

use cli::{Cli, Command};
use client::DroplrClient;
use config::Config;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Auth { email, password } => cmd_auth(&email, &password),
        Command::Upload { files, copy } => cmd_upload(&files, copy),
        Command::List {
            amount,
            drop_type,
            offset,
        } => cmd_list(offset, amount, &drop_type),
        Command::Delete { code } => cmd_delete(&code),
        Command::Watch {
            directory,
            pattern,
            copy,
            debounce_ms,
        } => cmd_watch(&directory, pattern.as_deref(), copy, debounce_ms),
    }
}

fn cmd_auth(email: &str, password: &str) -> Result<()> {
    Config::save(email, password)?;
    eprintln!("Credentials saved.");
    Ok(())
}

fn cmd_upload(files: &[String], copy: bool) -> Result<()> {
    let config = Config::load()?;
    let client = DroplrClient::new(&config.auth_token);
    let mut stdin_used = false;
    let mut last_link = String::new();

    for file in files {
        if file == "-" {
            if stdin_used {
                eprintln!("Already uploaded from stdin, skipping");
                continue;
            }
            stdin_used = true;

            let mut buf = Vec::new();
            io::stdin()
                .read_to_end(&mut buf)
                .context("Failed to read stdin")?;

            let mut tmp = tempfile::Builder::new()
                .prefix("droplr-upload-")
                .suffix(".bin")
                .tempfile()
                .context("Failed to create temp file")?;

            io::copy(&mut buf.as_slice(), &mut tmp)
                .context("Failed to write stdin to temp file")?;

            let resp = client.upload(tmp.path(), "stdin.bin")?;
            println!("{}", resp.shortlink);
            last_link = resp.shortlink;
        } else {
            let path = Path::new(file);
            let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or(file);

            let resp = client.upload(path, filename)?;
            println!("{}", resp.shortlink);
            last_link = resp.shortlink;
        }
    }

    if copy && !last_link.is_empty() {
        let mut clipboard = arboard::Clipboard::new().context("Failed to access clipboard")?;
        clipboard
            .set_text(&last_link)
            .context("Failed to copy to clipboard")?;
        eprintln!("Copied to clipboard.");
    }

    Ok(())
}

fn cmd_list(offset: u32, amount: u32, drop_type: &str) -> Result<()> {
    let config = Config::load()?;
    let client = DroplrClient::new(&config.auth_token);
    let drops = client.list(offset, amount, drop_type)?;

    if drops.is_empty() {
        eprintln!("No drops found.");
        return Ok(());
    }

    for drop in &drops {
        println!(
            "{}\t{}\t{}\t{}",
            drop.code,
            drop.drop_type,
            format_size(drop.size),
            drop.title,
        );
    }

    Ok(())
}

fn cmd_delete(code: &str) -> Result<()> {
    let config = Config::load()?;
    let client = DroplrClient::new(&config.auth_token);
    client.delete(code)?;
    eprintln!("Deleted {code}.");
    Ok(())
}

fn cmd_watch(directory: &Path, pattern: Option<&str>, copy: bool, debounce_ms: u64) -> Result<()> {
    let config = Config::load()?;
    let client = DroplrClient::new(&config.auth_token);

    let compiled_pattern = pattern
        .map(|p| glob::Pattern::new(p).context("Invalid glob pattern"))
        .transpose()?;

    let watch_config = watch::WatchConfig {
        directory: directory.to_path_buf(),
        pattern: compiled_pattern,
        copy,
        debounce: std::time::Duration::from_millis(debounce_ms),
    };

    watch::run(&client, &watch_config)
}

#[allow(clippy::cast_precision_loss)]
fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.1}G", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1}M", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1}K", bytes as f64 / KB as f64)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_size_bytes() {
        assert_eq!(format_size(0), "0B");
        assert_eq!(format_size(1), "1B");
        assert_eq!(format_size(1023), "1023B");
    }

    #[test]
    fn format_size_kilobytes() {
        assert_eq!(format_size(1024), "1.0K");
        assert_eq!(format_size(1536), "1.5K");
        assert_eq!(format_size(1024 * 1024 - 1), "1024.0K");
    }

    #[test]
    fn format_size_megabytes() {
        assert_eq!(format_size(1024 * 1024), "1.0M");
        assert_eq!(format_size(5 * 1024 * 1024), "5.0M");
    }

    #[test]
    fn format_size_gigabytes() {
        assert_eq!(format_size(1024 * 1024 * 1024), "1.0G");
        assert_eq!(format_size(2 * 1024 * 1024 * 1024), "2.0G");
    }
}
