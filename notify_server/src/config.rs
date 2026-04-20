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
        let mut ret: Self = match (
            File::open("notify.yml"),
            env::var("NOTIFY_CONFIG"),
        ) {
            (Ok(file), _) => serde_yaml::from_reader(file),
            (_, Ok(config)) => serde_yaml::from_reader(File::open(config)?),
            _ => bail!("Failed to load config"),
        }?;
        if let Ok(db_url) = env::var("DATABASE_URL") {
            ret.server.db_url = db_url;
        }
        if let Ok(pk) = env::var("CHAT_AUTH_PUBLIC_KEY") {
            ret.auth.pk = normalize_pem(pk);
        }
        if ret.auth.pk.trim().is_empty() {
            bail!("CHAT_AUTH_PUBLIC_KEY is required");
        }
        Ok(ret)
    }
}

fn normalize_pem(value: String) -> String {
    value.replace("\\n", "\n")
}
