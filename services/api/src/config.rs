use anyhow::Context;

pub struct Config {
    pub database_url: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let port = match std::env::var("API_PORT") {
            Ok(value) => value.parse().context("API_PORT must be a valid port")?,
            Err(_) => 3000,
        };

        Ok(Self { database_url, port })
    }
}
