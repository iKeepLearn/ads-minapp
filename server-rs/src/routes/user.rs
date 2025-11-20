use crate::constants;
use crate::error::Error;
use crate::models::User;
use crate::routes::AppState;
use crate::structs::{AuthSign, AuthSignResponse, IsAdminResponse};
use actix_web::{FromRequest, HttpMessage, HttpRequest, Responder, error::ErrorUnauthorized, web};
use chrono::{TimeDelta, Utc};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use std::future::Future;
use std::pin::Pin;
use tracing::error;
use validator::Validate;
use wechat_minapp::user::User as WechatUser;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPlayload {
    pub sub: String,
    pub exp: usize,
}

#[derive(Debug)]
pub struct AuthenticatedUser {
    pub openid: String,
    pub is_admin: bool,
}

impl FromRequest for AuthenticatedUser {
    type Error = actix_web::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut actix_web::dev::Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            let state = req
                .app_data::<web::Data<AppState>>()
                .ok_or(ErrorUnauthorized(constants::MESSAGE_UNAUTHORIZED))?;

            let value = req.extensions().get::<TokenPlayload>().cloned();
            match value {
                Some(token_playload) => {
                    let openid = token_playload.sub;
                    let user = sqlx::query("SELECT openid,user_role FROM users WHERE openid = $1")
                        .bind(&openid)
                        .fetch_one(&state.pool)
                        .await
                        .map_err(|e| {
                            error!("get user role database error: {}", e);
                            ErrorUnauthorized(constants::MESSAGE_INVALID_TOKEN)
                        })?;
                    let user_role = user.try_get("user_role").unwrap_or("guest");
                    Ok(AuthenticatedUser {
                        openid,
                        is_admin: user_role == "admin",
                    })
                }
                None => Err(actix_web::error::ErrorUnauthorized(
                    constants::MESSAGE_UNAUTHORIZED,
                )),
            }
        })
    }
}

pub async fn sign(
    state: web::Data<AppState>,
    query: web::Json<AuthSign>,
) -> Result<impl Responder, Error> {
    query.validate()?;
    let client = state.wechat_minapp.client();
    let wechat_user = WechatUser::new(client);
    let credential = wechat_user.login(&query.code).await?;
    let jwt_key = state.jwt_token.clone();
    let two_days = TimeDelta::days(2);
    let exp: usize = (Utc::now() + two_days).timestamp() as usize;

    const QUERY: &str = "
        INSERT INTO users (id,openid, last_login_time) 
        VALUES ($1, $2, $3)
        ON CONFLICT (openid) 
        DO UPDATE SET 
            last_login_time = EXCLUDED.last_login_time
        RETURNING *;
        ";

    let now = Utc::now();
    let user_info = sqlx::query_as::<_, User>(QUERY)
        .bind(uuid::Uuid::new_v4())
        .bind(credential.open_id())
        .bind(now)
        .fetch_one(&state.pool)
        .await?;

    let token_playload = TokenPlayload {
        sub: user_info.openid.clone(),
        exp,
    };

    let access_token = jsonwebtoken::encode(
        &Header::default(),
        &token_playload,
        &EncodingKey::from_secret(jwt_key.as_bytes()),
    )?;

    let user = AuthSignResponse {
        expire_time: exp,
        access_token,
        openid: user_info.openid,
    };

    Ok(web::Json(user))
}

pub async fn is_admin(user: AuthenticatedUser) -> Result<impl Responder, Error> {
    Ok(web::Json(IsAdminResponse {
        is_admin: user.is_admin,
    }))
}

pub fn configure_auth_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/auth").route("/signin", web::post().to(sign)));
}

pub fn configure_user_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/user").route("/is_admin", web::get().to(is_admin)));
}
