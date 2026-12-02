use serde::Deserialize;
use serde_yaml;
use std::borrow::Cow;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct ServiceConfig {
    pub base_url: String,
    pub timeout: u64,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseConfig {
    pub path: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub login: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub services: HashMap<String, ServiceConfig>,
    pub database: DatabaseConfig,
}

impl AppConfig {
    pub fn build_from_yaml(path: &str) -> Result<Self, Box<dyn Error>> {
        let _ = dotenvy::dotenv();
        let raw_yaml = fs::read_to_string(path)?;
        let expanded_yaml =
            shellexpand::env_with_context(&raw_yaml, |var_name: &str| match env::var(var_name) {
                Ok(val) => Ok(Some(Cow::Owned(val))),
                Err(_) => Err(env::VarError::NotPresent),
            })?;
        let config: AppConfig = serde_yaml::from_str(&expanded_yaml)?;
        Ok(config)
    }
}
