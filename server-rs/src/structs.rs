use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct AuthSign {
    #[validate(length(min = 10, message = "code 不能为空"))]
    pub code: String,
}

#[derive(Serialize, Deserialize)]
pub struct AuthSignResponse {
    pub access_token: String,
    pub expire_time: usize,
    pub openid: String,
}

#[derive(Serialize, Deserialize)]
pub struct IsAdminResponse {
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
}

#[derive(Serialize, Validate, Deserialize)]
pub struct IdQuery {
    #[validate(length(min = 1, message = "id不能为空"))]
    pub id: String,
}

#[derive(Serialize, Validate, Deserialize)]
pub struct KeywordQuery {
    #[validate(length(min = 1, message = "关键字不能为空"))]
    pub keyword: String,
}
