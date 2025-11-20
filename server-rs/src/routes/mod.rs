pub mod file;
pub mod resource;
pub mod user;

use crate::config::{AllConfig, MinappConfig};
use actix_web::web;
use sqlx::{Pool, Postgres};
use wechat_minapp::client::WechatMinappSDK;

#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: Pool<Postgres>,
    pub jwt_token: String,
    pub upload_path: String,
    pub wechat_minapp: WechatMinapp,
}

#[derive(Debug, Clone)]
pub struct WechatMinapp {
    client: WechatMinappSDK,
}

impl WechatMinapp {
    pub fn new(config: &MinappConfig) -> Self {
        let client = WechatMinappSDK::new(&config.secret_id, &config.secret_key);

        WechatMinapp { client }
    }
    pub fn client(&self) -> WechatMinappSDK {
        self.client.clone()
    }
}

impl AppState {
    pub fn new(pool: Pool<Postgres>, config: AllConfig) -> AppState {
        let wechat_minapp = WechatMinapp::new(&config.minapp);
        AppState {
            pool,
            jwt_token: config.app.jwt_token,
            upload_path: config.app.upload_path,
            wechat_minapp,
        }
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    user::configure_auth_routes(cfg);
    user::configure_user_routes(cfg);
    file::configure_file_routes(cfg);
    resource::configure_resource_routes(cfg);
    // configure_setting_routes(cfg, rate_limit);
}
