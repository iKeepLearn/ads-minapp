use clap::Parser;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;
use wdxz_server::cli::{Cli, Commands, install_systemd_service};
use wdxz_server::config::AllConfig;
use wdxz_server::db::{add_admin, connect, migrate};
use wdxz_server::error::Error;
use wdxz_server::server::start_server;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    let env_filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    let config = AllConfig::load(&cli.config)?;
    let db_pool = connect(&config.app.database_url).await?;

    match cli.command {
        Commands::Migrate => {
            println!("database migrate start ....");
            migrate(&db_pool).await?;
            println!("database migrate complete");
        }
        Commands::Run => {
            start_server(config, db_pool).await?;
        }
        Commands::Install {
            bin,
            log_file,
            user,
            group,
        } => {
            install_systemd_service(&bin, &log_file, user.as_deref(), group.as_deref())?;
        }
        Commands::Admin { openid } => {
            add_admin(&db_pool, &openid).await?;
        }
        Commands::Version => {
            println!("jigongtian server v{}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}
