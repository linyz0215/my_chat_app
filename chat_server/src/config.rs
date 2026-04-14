use std::{env, fs::File, path::PathBuf};
use anyhow::{Result, bail};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub auth: AuthConfig,
}


#[derive(Deserialize, Debug)]
pub struct ServerConfig {
    pub port: u16,
    pub(crate) db_url: String,
    pub(crate) base_dir: PathBuf,
}

#[derive(Deserialize, Debug)]
pub struct AuthConfig {
    pub(crate) pk: String,
    pub(crate) sk: String,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let ret = match (
            File::open("app.yml"),
            env::var("APP_CONFIG"),
        ) {
            (Ok(file), _) => serde_yaml::from_reader(file),
            (_, Ok(var)) => serde_yaml::from_reader(File::open(var)?),
            _ => bail!("No configuration file found"),
        }?;
        Ok(ret)
    }
}