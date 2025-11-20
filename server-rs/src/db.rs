use crate::error::Error;
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use std::time::Duration;
use tracing::{error, info};

pub async fn connect(database_url: &str) -> Result<Pool<Postgres>, Error> {
    PgPoolOptions::new()
        .max_connections(20)
        .max_lifetime(Duration::from_secs(30 * 60)) // 30 mins
        .connect(database_url)
        .await
        .map_err(|err| {
            error!("db: connecting to DB: {}", err);
            err.into()
        })
}

pub async fn migrate(db: &Pool<Postgres>) -> Result<(), Error> {
    sqlx::migrate!("./_migrations").run(db).await.map_err(|err| {
        error!("db migrate err {}", &err);
        err.into()
    })
}

pub async fn add_admin(db: &Pool<Postgres>, openid: &str) -> Result<(), Error> {
    const QUERY: &str = r#"
   UPDATE users SET user_role = 'admin' 
   WHERE openid = $1;
   "#;
    match sqlx::query(QUERY).bind(openid).execute(db).await {
        Ok(_) => {
            info!("管理员添加成功");
            Ok(())
        }
        Err(e) => {
            error!("add admin err:{}", e);
            Err(Error::internal("添加管理员失败，请检查 openid 是否正确"))
        }
    }
}
