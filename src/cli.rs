use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "droplr", about = "Droplr CLI", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Store Droplr credentials
    Auth {
        /// Droplr account email
        #[arg(long)]
        email: String,

        /// Droplr account password
        #[arg(long)]
        password: String,
    },

    /// Upload files to Droplr
    Upload {
        /// Files to upload (use `-` for stdin)
        #[arg(required = true)]
        files: Vec<String>,

        /// Copy the last shortlink to clipboard
        #[arg(short, long)]
        copy: bool,
    },

    /// List recent drops
    List {
        /// Number of drops to show
        #[arg(short = 'n', long, default_value = "10")]
        amount: u32,

        /// Filter by type (ALL, IMAGE, VIDEO, AUDIO, FILE, LINK, NOTE)
        #[arg(short = 't', long = "type", default_value = "ALL")]
        drop_type: String,

        /// Offset for pagination
        #[arg(long, default_value = "0")]
        offset: u32,
    },

    /// Delete a drop
    Delete {
        /// Drop code to delete
        code: String,
    },

    /// Watch a directory and auto-upload new files
    Watch {
        /// Directory to watch for new files
        directory: PathBuf,

        /// Only upload files matching this glob pattern (e.g. "*.png")
        #[arg(short, long)]
        pattern: Option<String>,

        /// Copy each shortlink to clipboard after upload
        #[arg(short, long)]
        copy: bool,

        /// Debounce delay in milliseconds
        #[arg(long, default_value = "500")]
        debounce_ms: u64,
    },
}
