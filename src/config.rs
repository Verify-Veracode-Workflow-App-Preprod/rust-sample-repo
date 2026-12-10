use std::env;

/// Application configuration
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_name: String,
    pub version: String,
    pub debug: bool,
}

impl AppConfig {
    pub fn new() -> Self {
        Self {
            app_name: "Rust App".to_string(),
            version: "0.1.0".to_string(),
            debug: env::var("DEBUG").is_ok(),
        }
    }

    pub fn from_env() -> Self {
        let mut config = Self::new();
        if let Ok(app_name) = env::var("APP_NAME") {
            config.app_name = app_name;
        }
        if let Ok(version) = env::var("APP_VERSION") {
            config.version = version;
        }
        config
    }

    pub fn print_info(&self) {
        println!("=== {} v{} ===", self.app_name, self.version);
        println!("Debug mode: {}", self.debug);
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::new()
    }
}
