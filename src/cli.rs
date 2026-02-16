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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_auth() {
        let cli = Cli::try_parse_from([
            "droplr",
            "auth",
            "--email",
            "user@example.com",
            "--password",
            "secret",
        ])
        .unwrap();
        match cli.command {
            Command::Auth { email, password } => {
                assert_eq!(email, "user@example.com");
                assert_eq!(password, "secret");
            }
            _ => panic!("Expected Auth command"),
        }
    }

    #[test]
    fn parse_upload_single_file() {
        let cli = Cli::try_parse_from(["droplr", "upload", "file.txt"]).unwrap();
        match cli.command {
            Command::Upload { files, copy } => {
                assert_eq!(files, vec!["file.txt"]);
                assert!(!copy);
            }
            _ => panic!("Expected Upload command"),
        }
    }

    #[test]
    fn parse_upload_with_copy() {
        let cli = Cli::try_parse_from(["droplr", "upload", "--copy", "a.txt", "b.txt"]).unwrap();
        match cli.command {
            Command::Upload { files, copy } => {
                assert_eq!(files, vec!["a.txt", "b.txt"]);
                assert!(copy);
            }
            _ => panic!("Expected Upload command"),
        }
    }

    #[test]
    fn parse_list_defaults() {
        let cli = Cli::try_parse_from(["droplr", "list"]).unwrap();
        match cli.command {
            Command::List {
                amount,
                drop_type,
                offset,
            } => {
                assert_eq!(amount, 10);
                assert_eq!(drop_type, "ALL");
                assert_eq!(offset, 0);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn parse_list_with_options() {
        let cli =
            Cli::try_parse_from(["droplr", "list", "-n", "5", "-t", "IMAGE", "--offset", "10"])
                .unwrap();
        match cli.command {
            Command::List {
                amount,
                drop_type,
                offset,
            } => {
                assert_eq!(amount, 5);
                assert_eq!(drop_type, "IMAGE");
                assert_eq!(offset, 10);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn parse_delete() {
        let cli = Cli::try_parse_from(["droplr", "delete", "abc123"]).unwrap();
        match cli.command {
            Command::Delete { code } => assert_eq!(code, "abc123"),
            _ => panic!("Expected Delete command"),
        }
    }

    #[test]
    fn parse_watch_minimal() {
        let cli = Cli::try_parse_from(["droplr", "watch", "/tmp"]).unwrap();
        match cli.command {
            Command::Watch {
                directory,
                pattern,
                copy,
                debounce_ms,
            } => {
                assert_eq!(directory, PathBuf::from("/tmp"));
                assert!(pattern.is_none());
                assert!(!copy);
                assert_eq!(debounce_ms, 500);
            }
            _ => panic!("Expected Watch command"),
        }
    }

    #[test]
    fn parse_watch_with_options() {
        let cli = Cli::try_parse_from([
            "droplr",
            "watch",
            "/tmp",
            "--pattern",
            "*.png",
            "--copy",
            "--debounce-ms",
            "1000",
        ])
        .unwrap();
        match cli.command {
            Command::Watch {
                directory,
                pattern,
                copy,
                debounce_ms,
            } => {
                assert_eq!(directory, PathBuf::from("/tmp"));
                assert_eq!(pattern.as_deref(), Some("*.png"));
                assert!(copy);
                assert_eq!(debounce_ms, 1000);
            }
            _ => panic!("Expected Watch command"),
        }
    }

    #[test]
    fn upload_requires_files() {
        let result = Cli::try_parse_from(["droplr", "upload"]);
        assert!(result.is_err());
    }

    #[test]
    fn auth_requires_email_and_password() {
        let result = Cli::try_parse_from(["droplr", "auth", "--email", "user@example.com"]);
        assert!(result.is_err());
    }

    #[test]
    fn delete_requires_code() {
        let result = Cli::try_parse_from(["droplr", "delete"]);
        assert!(result.is_err());
    }
}
