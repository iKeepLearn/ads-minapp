use crate::error::Error;
use config::{Config, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AllConfig {
    pub app: AppConfig,
    pub minapp: MinappConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub jwt_token: String,
    pub upload_path: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MinappConfig {
    pub secret_id: String,
    pub secret_key: String,
}

impl AllConfig {
    pub fn load(config_path: &str) -> Result<AllConfig, Error> {
        let config_builder = Config::builder()
            // 加载配置文件
            .add_source(File::with_name(config_path))
            .build()?;

        let config = config_builder.try_deserialize()?;

        Ok(config)
    }
}
