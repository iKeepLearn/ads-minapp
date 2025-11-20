use crate::constants;
use crate::error::ErrorResponse;
use crate::routes::AppState;
use crate::routes::user::TokenPlayload;
use actix_web::{
    Error, HttpMessage, HttpResponse,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    error::InternalError,
    middleware::Next,
    web::Data,
};
use actix_web::{http::StatusCode, http::header::HeaderValue, web};
use chrono::Duration;
use jsonwebtoken::{DecodingKey, TokenData, Validation};
use sqlx::Row;
use tracing::error;

pub fn decode_token(
    header: &HeaderValue,
    key: &str,
) -> jsonwebtoken::errors::Result<TokenData<TokenPlayload>> {
    let authen_str = header.to_str().expect("authen str should valid");
    let token = authen_str[6..authen_str.len()].trim();
    jsonwebtoken::decode::<TokenPlayload>(
        &token,
        &DecodingKey::from_secret(key.as_bytes()),
        &Validation::default(),
    )
}

pub async fn verify_token(
    token_data: &TokenData<TokenPlayload>,
    state: &web::Data<AppState>,
) -> Option<TokenPlayload> {
    let openid = &token_data.claims.sub;
    let user = sqlx::query("SELECT openid,user_role FROM users WHERE openid = $1")
        .bind(openid)
        .fetch_one(&state.pool)
        .await
        .ok();

    match user {
        Some(info) => {
            let res = info.try_get("openid");
            match res {
                Ok(sub) => Some(TokenPlayload {
                    sub,
                    exp: Duration::days(2).num_milliseconds() as usize,
                }),
                Err(e) => {
                    error!("verify_token error:{}", e);
                    None
                }
            }
        }
        None => None,
    }
}

pub fn is_auth_header_valid(authen_header: &HeaderValue) -> bool {
    if let Ok(authen_str) = authen_header.to_str() {
        return authen_str.starts_with("bearer") || authen_str.starts_with("Bearer");
    }

    false
}

fn invalid_auth() -> Error {
    let error_response = ErrorResponse::new(
        constants::MESSAGE_UNAUTHORIZED,
        StatusCode::UNAUTHORIZED.as_u16(),
    );
    InternalError::from_response(
        constants::MESSAGE_UNAUTHORIZED,
        HttpResponse::Unauthorized().json(error_response),
    )
    .into()
}

pub async fn async_auth_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let req_path = req.path();
    let should_check = constants::IGNORE_ROUTES
        .iter()
        .all(|route| !req_path.starts_with(*route));

    if should_check {
        let auth_header = req.headers().get(constants::AUTHORIZATION);

        match auth_header {
            Some(header) => {
                if !is_auth_header_valid(header) || header.to_str().is_err() {
                    return Err(invalid_auth());
                }
                let state = req.app_data::<Data<AppState>>();
                if state.is_none() {
                    return Err(invalid_auth());
                }

                let token_data =
                    decode_token(header, &state.expect("state should valid").jwt_token);

                if token_data.is_err() {
                    return Err(invalid_auth());
                }

                let verify_token = verify_token(
                    &token_data.expect("token data should valid"),
                    state.expect("state should valid"),
                )
                .await;

                if verify_token.is_none() {
                    return Err(invalid_auth());
                }
                let token_value = verify_token.expect("verify token should valid");

                req.extensions_mut().insert(token_value);
            }
            None => return Err(invalid_auth()),
        };
    }

    let res = next.call(req).await?;

    Ok(res)
}
