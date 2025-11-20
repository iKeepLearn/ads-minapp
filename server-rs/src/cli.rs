use crate::error::Error;
use clap::{Parser, Subcommand};
use systemd_service::{ServiceConfig, SystemdService};

#[derive(Parser)]
#[command(name = "wdxz actix web server")]
#[command(about = "wdxz actix web server", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// config file path
    #[arg(short, long)]
    pub config: String,
}

#[derive(Subcommand)]
pub enum Commands {
    ///Database migrate
    Migrate,

    /// Run server
    Run,

    /// Show tool version
    Version,

    /// Install systemd service
    Install {
        /// bin file path
        #[arg(short, long)]
        bin: String,

        /// log file path
        #[arg(short, long)]
        log_file: String,

        /// execute user name
        #[arg(short, long)]
        user: Option<String>,

        /// execute group name
        #[arg(short, long)]
        group: Option<String>,
    },

    /// add admin
    Admin {
        /// user openid
        #[arg(short, long)]
        openid: String,
    },
}

pub fn install_systemd_service(
    bin: &str,
    log_file: &str,
    user: Option<&str>,
    group: Option<&str>,
) -> Result<(), Error> {
    let user = user.unwrap_or("www-data");
    let group = group.unwrap_or("www-data");
    let config = ServiceConfig::new("wdxz-server", bin, "wdxz rust server")
        .user(user)
        .group(group)
        .restart("always")
        .restart_sec(10)
        .after(vec![
            "network.target".to_string(),
            "nginx.service".to_string(),
        ])
        .environment(vec![
            ("RUST_LOG".to_string(), "info".to_string()),
            ("PORT".to_string(), "9999".to_string()),
        ])
        .log_file(log_file);

    let systemd = SystemdService::new(config);

    let content = systemd.generate();
    println!("Generated service file:\n{}", content);

    systemd.install_and_enable()?;
    systemd.start()?;

    Ok(())
}
