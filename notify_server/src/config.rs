use std::{env, fs::File};

use anyhow::bail;
use anyhow::Result;
use serde::Deserialize;




#[derive(Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub auth: AuthConfig,
}

#[derive(Deserialize)]
pub struct ServerConfig {
    pub port: u16,
    pub db_url: String,
}

#[derive(Deserialize)]
pub struct AuthConfig {
    pub pk: String,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let ret = match (
            File::open("notify.yml"),
            env::var("NOTIFY_CONFIG"),
        ) {
            (Ok(file), _) => serde_yaml::from_reader(file),
            (_, Ok(config)) => serde_yaml::from_reader(File::open(config)?),
            _ => bail!("Failed to load config"),
        };
        Ok(ret?)
    }
}