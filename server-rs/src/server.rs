use crate::config::AllConfig;
use crate::error::Error;
use crate::middleware::async_auth_middleware;
use crate::routes::{AppState, config};
use actix_web::{
    App, HttpServer, Result,
    dev::ServerHandle,
    middleware::{self, Compress, from_fn},
    web,
};
use sqlx::{Pool, Postgres};
use tokio::signal::unix::SignalKind;

pub async fn start_server(config: AllConfig, db_pool: Pool<Postgres>) -> Result<(), Error> {
    let port = config.app.port;
    let app_state = AppState::new(db_pool, config);
    let server = create_server(app_state, port)?;

    let mut interrupt = tokio::signal::unix::signal(SignalKind::interrupt())?;
    let mut terminate = tokio::signal::unix::signal(SignalKind::terminate())?;

    tokio::select! {
      _ = tokio::signal::ctrl_c() => {
        tracing::warn!("Received ctrl-c, shutting down gracefully...");
      }
      _ = interrupt.recv() => {
        tracing::warn!("Received interrupt, shutting down gracefully...");
      }
      _ = terminate.recv() => {
        tracing::warn!("Received terminate, shutting down gracefully...");
      }
    }

    server.stop(true).await;

    Ok(())
}

fn create_server(app_state: AppState, port: u16) -> Result<ServerHandle, Error> {
    let server = HttpServer::new(move || {
        App::new()
            .wrap(middleware::Logger::new(
                "%{r}a '%r' %s %b '%{Referer}i' '%{User-Agent}i' '%{request-id}i' %T",
            ))
            .wrap(Compress::default())
            .wrap(from_fn(async_auth_middleware))
            .app_data(web::Data::new(app_state.clone()))
            .configure(config)
    })
    .bind(("0.0.0.0", port))?
    .run();

    let handler = server.handle();
    tokio::task::spawn(server);
    Ok(handler)
}
