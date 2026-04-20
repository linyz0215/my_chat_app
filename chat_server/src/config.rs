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
        let mut ret: Self = match (
            File::open("app.yml"),
            env::var("APP_CONFIG"),
        ) {
            (Ok(file), _) => serde_yaml::from_reader(file),
            (_, Ok(var)) => serde_yaml::from_reader(File::open(var)?),
            _ => bail!("No configuration file found"),
        }?;
        if let Ok(db_url) = env::var("DATABASE_URL") {
            ret.server.db_url = db_url;
        }
        if let Ok(base_dir) = env::var("CHAT_BASE_DIR") {
            ret.server.base_dir = PathBuf::from(base_dir);
        }
        if let Ok(pk) = env::var("CHAT_AUTH_PUBLIC_KEY") {
            ret.auth.pk = normalize_pem(pk);
        }
        if let Ok(sk) = env::var("CHAT_AUTH_PRIVATE_KEY") {
            ret.auth.sk = normalize_pem(sk);
        }
        if ret.auth.pk.trim().is_empty() {
            bail!("CHAT_AUTH_PUBLIC_KEY is required");
        }
        if ret.auth.sk.trim().is_empty() {
            bail!("CHAT_AUTH_PRIVATE_KEY is required");
        }
        Ok(ret)
    }
}

fn normalize_pem(value: String) -> String {
    value.replace("\\n", "\n")
}
