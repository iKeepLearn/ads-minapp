use crate::error::Error;
use crate::routes::AppState;
use crate::routes::user::AuthenticatedUser;
use actix_files::NamedFile;
use actix_multipart::form::MultipartForm;
use actix_multipart::form::bytes::Bytes;
use actix_web::{Responder, web};
use humansize::{DECIMAL, format_size};
use serde_json::json;
use std::{fs, path::Path};
use tokio::{fs::File, io::AsyncWriteExt};

#[derive(Debug, MultipartForm)]
pub struct UploadFile {
    #[multipart(limit = "100MB")]
    pub file: Bytes,
}

pub async fn upload_file(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    MultipartForm(data): MultipartForm<UploadFile>,
) -> Result<impl Responder, Error> {
    if !user.is_admin {
        return Err(Error::invalid_permission("管理员才可上传"));
    }

    let upload_path = &state.upload_path;
    let file_buffer = data.file.data.to_vec();
    let file_ext = infer::get(&file_buffer)
        .expect("文件类型应该已知")
        .extension();
    let file_name = format!("{}.{}", uuid::Uuid::new_v4(), file_ext);
    let file_path = Path::new(upload_path).join(&file_name);
    let mut file = File::create(file_path).await?;
    file.write_all(&file_buffer).await?;
    let file_size = format_size(file_buffer.len(), DECIMAL);
    Ok(web::Json(
        json!({"result":{"fileName": file_name, "fileSizeReadable":file_size}}),
    ))
}

pub async fn get_file(
    state: web::Data<AppState>,
    id: web::Path<String>,
) -> Result<impl Responder, Error> {
    let upload_path = &state.upload_path;

    let file_path = Path::new(upload_path).join(id.into_inner());

    println!("file_path:{:?}", file_path.to_str());

    let canonicalized_path = fs::canonicalize(&file_path)?;

    if !canonicalized_path.starts_with(upload_path) || !file_path.exists() {
        return Err(Error::bad_request("请检查文件名"));
    }

    Ok(NamedFile::open(file_path)?)
}

pub fn configure_file_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/file")
            .route("/upload", web::post().to(upload_file))
            .route("/item/{id}", web::get().to(get_file)),
    );
}
