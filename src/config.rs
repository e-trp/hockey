use serde::Deserialize;
use serde_yaml;
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;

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
        let file = File::open(path)?;
        Ok(serde_yaml::from_reader(file)?)
    }
}
