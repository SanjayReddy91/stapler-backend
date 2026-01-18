use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database_url: String,
    //pub jwt_secret: String,
    pub server_host: String,
    pub server_port: u16,
    pub github_token: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Config {
            database_url: std::env::var("DATABASE_URL")?,
            //jwt_secret: std::env::var("JWT_SECRET")?,
            server_host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()?,
            github_token: std::env::var("GITHUB_TOKEN")
                .unwrap_or_else(|_| "notRealToken".to_string()),
        })
    }
}
