use crate::utils::format_date_time;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::prelude::FromRow;

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub order: i32,
    pub is_delete: bool,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct CategoryLite {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct DownloadHistory {
    pub id: String,
    pub openid: String,
    pub resource_id: String,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct FileType {
    pub id: String,
    pub name: String,
    pub order: i32,
    pub icon: Option<String>,
    pub is_delete: bool,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct FileTypeLite {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct LoginInfo {
    pub id: i32,
    pub code: String,
    pub device_info: Value,
    pub create_time: DateTime<Utc>,
    pub ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct Resource {
    pub id: String,
    pub name: String,
    pub intro: Option<String>,
    pub category_id: String,
    pub file_type_id: String,
    pub file_size: Option<String>,
    pub file_id: String,
    pub order: i32,
    pub is_delete: bool,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct User {
    pub id: String,
    pub openid: String,
    pub create_time: DateTime<Utc>,
    pub last_login_time: DateTime<Utc>,
    pub nick_name: String,
    pub avatar_url: String,
    pub share_qr: Option<String>,
    pub user_role: String,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceDetail {
    pub id: String,
    pub name: String,
    pub intro: Option<String>,
    pub category_name: String,
    pub file_type_name: String,
    pub icon: String,
    #[serde(with = "format_date_time")]
    pub create_time: DateTime<Utc>,
    pub file_size: String,
    pub file_id: String,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
pub struct StringId {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, FromRow, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadHistoryDetail {
    pub id: String,
    pub name: String,
    pub intro: Option<String>,
    pub category_name: String,
    pub file_type_name: String,
    pub icon: String,
    #[serde(with = "format_date_time")]
    pub create_time: DateTime<Utc>,
    pub resource_id: String,
}
