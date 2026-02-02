use crate::error::{LightError, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub hue_config: HueConfig,
    #[serde(default)]
    pub aliases: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct HueConfig {
    pub url: String,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
    pub username: Option<String>,
    pub clientkey: Option<String>,
    pub file: Option<String>,
}

fn default_timeout() -> u64 {
    10
}

impl Config {
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .map_err(|e| LightError::Config(format!("Cannot read config: {}", e)))?;

        toml::from_str(&content)
            .map_err(|e| LightError::Config(format!("Invalid config: {}", e)))
    }

    pub fn default_path() -> Option<std::path::PathBuf> {
        dirs::config_dir().map(|p| p.join("lightchanger").join("config.toml"))
    }

    
    pub fn create_template() -> Result<std::path::PathBuf> {
        let path = Self::default_path()
            .ok_or_else(|| LightError::Config("Cannot determine config directory".to_string()))?;

        if path.exists() {
            return Err(LightError::Config(format!(
                "Config already exists at {}",
                path.display()
            )));
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| LightError::Config(format!("Cannot create config directory: {}", e)))?;
        }

        let template = r#"[hue]
url = "http://YOUR_HUE_IP"
timeout = 10

#username = "USERNAME"
#clientkey = "CLIENTKEY"

# Optional: Define aliases for quick access
[aliases]
# bedroom.lamp1 = "Lamp 1"
# desktop.lamp = "Lamp 2"
"#;

        fs::write(&path, template)
            .map_err(|e| LightError::Config(format!("Cannot write config: {}", e)))?;

        // Set permissions to 600 on Unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o600);
            fs::set_permissions(&path, perms).ok();
        }

        Ok(path)
    }
}
