use crate::error::Error;
use crate::models::{CategoryLite, DownloadHistoryDetail, FileTypeLite, ResourceDetail, StringId};
use crate::routes::AppState;
use crate::routes::user::AuthenticatedUser;
use crate::structs::{IdQuery, KeywordQuery};
use actix_web::{Responder, web};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;
use validator::Validate;

#[derive(Validate, Deserialize, Serialize)]
pub struct AddResourceDto {
    #[validate(length(min = 1, message = "name不能为空"))]
    pub name: String,
    #[validate(length(min = 1, message = "category_id不能为空"))]
    pub category_id: String,
    #[validate(length(min = 1, message = "file_type_id不能为空"))]
    pub file_type_id: String,
    #[validate(length(min = 1, message = "file_size不能为空"))]
    pub file_size: String,
    #[validate(length(min = 1, message = "file_id不能为空"))]
    pub file_id: String,
}

pub async fn get_resource_list(state: web::Data<AppState>) -> Result<impl Responder, Error> {
    const QUERY: &str = r#"
    SELECT r.id, r.name, r.intro, r.create_time, r.file_size, r.file_id, c.name AS category_name, f.name AS file_type_name, f.icon
    FROM resource r
    LEFT JOIN category c ON r.category_id = c.id
    LEFT JOIN file_type f ON r.file_type_id = f.id
    WHERE r.is_delete = false
    ORDER BY r.create_time DESC;
    "#;

    let list = sqlx::query_as::<_, ResourceDetail>(QUERY)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(json!({"list":list})))
}

pub async fn get_resource_list_by_category_id(
    state: web::Data<AppState>,
    query: web::Query<IdQuery>,
) -> Result<impl Responder, Error> {
    query.validate()?;
    const QUERY: &str = r#"
    SELECT r.id, r.name, r.intro, r.create_time, r.file_size, r.file_id, c.name AS category_name, f.name AS file_type_name, f.icon
    FROM resource r
    LEFT JOIN category c ON r.category_id = c.id
    LEFT JOIN file_type f ON r.file_type_id = f.id
    WHERE r.is_delete = false AND r.category_id = $1
    ORDER BY r.create_time DESC;
    "#;

    let list = sqlx::query_as::<_, ResourceDetail>(QUERY)
        .bind(&query.id)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(json!({"list":list})))
}

pub async fn get_resource_list_by_keyword(
    state: web::Data<AppState>,
    query: web::Query<KeywordQuery>,
) -> Result<impl Responder, Error> {
    query.validate()?;
    let pattern = format!("%{}%", query.keyword);
    const QUERY: &str = r#"
    SELECT r.id, r.name, r.intro, r.create_time, r.file_size, r.file_id, c.name AS category_name, f.name AS file_type_name, f.icon
    FROM resource r
    LEFT JOIN category c ON r.category_id = c.id
    LEFT JOIN file_type f ON r.file_type_id = f.id
    WHERE r.is_delete = false AND r.name ILIKE  $1
    ORDER BY r.create_time DESC;
    "#;

    let list = sqlx::query_as::<_, ResourceDetail>(QUERY)
        .bind(pattern)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(json!({"list":list})))
}

pub async fn get_resource_by_id(
    state: web::Data<AppState>,
    query: web::Query<IdQuery>,
) -> Result<impl Responder, Error> {
    query.validate()?;
    const QUERY: &str = r#"
    SELECT r.id, r.name, r.intro, r.create_time, r.file_size, r.file_id, c.name AS category_name, f.name AS file_type_name, f.icon
    FROM resource r
    LEFT JOIN category c ON r.category_id = c.id
    LEFT JOIN file_type f ON r.file_type_id = f.id
    WHERE r.is_delete = false AND r.id = $1
    ORDER BY r.create_time DESC;
    "#;

    let result = sqlx::query_as::<_, ResourceDetail>(QUERY)
        .bind(&query.id)
        .fetch_one(&state.pool)
        .await?;
    Ok(web::Json(result))
}

pub async fn add_resource(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    web::Json(data): web::Json<AddResourceDto>,
) -> Result<impl Responder, Error> {
    if !user.is_admin {
        return Err(Error::invalid_permission("管理员才可以添加"));
    }
    data.validate()?;

    const QUERY: &str = r#"
    INSERT INTO resource(
                id,
                name,
                intro,
                category_id,
                file_type_id,
                file_size,
                file_id,
                update_time
                )
    VALUES($1, $2, $3, $4, $5, $6, $7, $8)
    RETURNING id;
    "#;

    let result = sqlx::query_as::<_, StringId>(QUERY)
        .bind(uuid::Uuid::new_v4())
        .bind(data.name)
        .bind("")
        .bind(data.category_id)
        .bind(data.file_type_id)
        .bind(data.file_size)
        .bind(data.file_id)
        .bind(Utc::now())
        .fetch_one(&state.pool)
        .await?;
    Ok(web::Json(json!({"result":result.id})))
}

pub async fn delete_resource(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    web::Json(data): web::Json<IdQuery>,
) -> Result<impl Responder, Error> {
    if !user.is_admin {
        return Err(Error::invalid_permission("管理员才可以添加"));
    }
    data.validate()?;

    const QUERY: &str = r#"
    UPDATE resource SET is_delete = true
    WHERE id = $1;
    "#;

    sqlx::query(QUERY)
        .bind(data.id)
        .execute(&state.pool)
        .await?;
    Ok(web::Json(json!({"result":"ok"})))
}

pub async fn get_category_list(state: web::Data<AppState>) -> Result<impl Responder, Error> {
    const QUERY: &str = r#"
    SELECT id, name
    FROM category
    WHERE is_delete = false
    ORDER BY "order" ASC;
    "#;

    let list = sqlx::query_as::<_, CategoryLite>(QUERY)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(list))
}

pub async fn get_file_type_list(state: web::Data<AppState>) -> Result<impl Responder, Error> {
    const QUERY: &str = r#"
    SELECT id, name
    FROM file_type
    WHERE is_delete = false
    ORDER BY "order" ASC;
    "#;

    let list = sqlx::query_as::<_, FileTypeLite>(QUERY)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(list))
}

pub async fn add_download_history(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    web::Json(data): web::Json<IdQuery>,
) -> Result<impl Responder, Error> {
    data.validate()?;

    const QUERY: &str = r#"
    INSERT INTO download_history(
                 id,
                 openid,
                 resource_id,
                 update_time
                )
    VALUES($1, $2, $3, $4)
    RETURNING id;
    "#;

    let result = sqlx::query_as::<_, StringId>(QUERY)
        .bind(uuid::Uuid::new_v4())
        .bind(user.openid)
        .bind(data.id)
        .bind(Utc::now())
        .fetch_one(&state.pool)
        .await?;
    Ok(web::Json(json!({"result":result.id})))
}

pub async fn get_download_history_list(
    state: web::Data<AppState>,
    user: AuthenticatedUser,
) -> Result<impl Responder, Error> {
    const QUERY: &str = r#"
    SELECT h.id, h.resource_id, r.name, r.intro, r.create_time, c.name AS category_name, f.name AS file_type_name, f.icon
    FROM download_history h
    LEFT JOIN resource r ON h.resource_id = r.id
    LEFT JOIN category c ON r.category_id = c.id
    LEFT JOIN file_type f ON r.file_type_id = f.id
    WHERE r.is_delete = false AND openid = $1
    ORDER BY r.create_time DESC;
    "#;

    let list = sqlx::query_as::<_, DownloadHistoryDetail>(QUERY)
        .bind(user.openid)
        .fetch_all(&state.pool)
        .await?;
    Ok(web::Json(json!({"list":list})))
}

pub fn configure_resource_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/resource")
            .route("", web::post().to(add_resource))
            .route("", web::delete().to(delete_resource))
            .route("/list", web::get().to(get_resource_list))
            .route("/category", web::get().to(get_category_list))
            .route("/file_type", web::get().to(get_file_type_list))
            .route(
                "/list/category",
                web::get().to(get_resource_list_by_category_id),
            )
            .route("/search", web::get().to(get_resource_list_by_keyword))
            .route("/item", web::get().to(get_resource_by_id))
            .route("/history", web::get().to(get_download_history_list))
            .route("/history", web::post().to(add_download_history)),
    );
}
