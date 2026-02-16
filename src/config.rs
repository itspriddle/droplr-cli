use anyhow::{Context, Result};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub auth_token: String,
}

fn config_dir() -> Result<PathBuf> {
    if let Ok(dir) = std::env::var("DROPLR_CONFIG_DIR") {
        return Ok(PathBuf::from(dir));
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Serialize tests that share the DROPLR_CONFIG_DIR env var
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn save_and_load_round_trip() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("DROPLR_CONFIG_DIR", tmp.path()) };

        Config::save("user@example.com", "secret123").unwrap();
        let config = Config::load().unwrap();

        let decoded = String::from_utf8(BASE64.decode(&config.auth_token).unwrap()).unwrap();
        assert_eq!(decoded, "user@example.com:secret123");

        unsafe { std::env::remove_var("DROPLR_CONFIG_DIR") };
    }

    #[test]
    fn load_missing_file_fails() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("DROPLR_CONFIG_DIR", tmp.path().join("nonexistent")) };

        let result = Config::load();
        assert!(result.is_err());

        unsafe { std::env::remove_var("DROPLR_CONFIG_DIR") };
    }

    #[cfg(unix)]
    #[test]
    fn save_sets_file_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("DROPLR_CONFIG_DIR", tmp.path()) };

        Config::save("user@example.com", "pass").unwrap();

        let path = tmp.path().join("config.toml");
        let perms = fs::metadata(&path).unwrap().permissions();
        assert_eq!(perms.mode() & 0o777, 0o600);

        unsafe { std::env::remove_var("DROPLR_CONFIG_DIR") };
    }
}
