use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub auth_token: String,
}

fn config_dir() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("Could not determine config directory")?
        .join("droplr");
    Ok(dir)
}

fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

impl Config {
    pub fn save(email: &str, password: &str) -> Result<()> {
        let token = BASE64.encode(format!("{email}:{password}"));
        let config = Config { auth_token: token };
        let contents = toml::to_string(&config).context("Failed to serialize config")?;

        let dir = config_dir()?;
        fs::create_dir_all(&dir).context("Failed to create config directory")?;

        let path = config_path()?;
        fs::write(&path, contents).context("Failed to write config file")?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
                .context("Failed to set config file permissions")?;
        }

        Ok(())
    }

    pub fn load() -> Result<Config> {
        let path = config_path()?;
        let contents = fs::read_to_string(&path).context(format!(
            "Could not read config file at {}\n\nRun `droplr auth --email <email> --password <password>` to configure credentials.",
            path.display()
        ))?;
        let config: Config = toml::from_str(&contents).context("Failed to parse config file")?;
        Ok(config)
    }
}
