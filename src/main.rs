#![forbid(unsafe_code)]

mod app;
mod ssh_handler;
mod ui;

use std::{env, path::PathBuf, sync::Arc, time::Duration};

use anyhow::{anyhow, Context, Result};
use russh::server::{Config, Server as _};
use tokio::{runtime::Builder, sync::Semaphore};

use ssh_handler::PortfolioServer;

pub const MAX_CONNECTIONS: usize = 50;
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(300);

fn main() -> Result<()> {

    let _ = dotenvy::from_path(".env");

    Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?
        .block_on(run())
}

#[cfg(unix)]
async fn shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    let mut term = signal(SignalKind::terminate()).expect("install SIGTERM handler");
    tokio::select! {
        _ = term.recv() => eprintln!("SIGTERM, shutting down"),
        _ = tokio::signal::ctrl_c() => eprintln!("SIGINT, shutting down"),
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    eprintln!("Ctrl-C, shutting down");
}

async fn run() -> Result<()> {
    let key_path = PathBuf::from(
        env::var("PORTFOLIO_HOST_KEY")
            .unwrap_or_else(|_| "/var/lib/portfolio/ssh_host_ed25519_key".into()),
    );
    let bind = env::var("PORTFOLIO_BIND").unwrap_or_else(|_| "0.0.0.0:2222".into());

    let key = russh::keys::load_secret_key(&key_path, None)
        .with_context(|| format!("loading host key {} (see Step 5.1)", key_path.display()))?;

    let config = Config {
        keys: vec![key],
        inactivity_timeout: Some(IDLE_TIMEOUT),
        auth_rejection_time: Duration::from_secs(2),
        max_auth_attempts: 3,
        window_size: 64 * 1024,
        maximum_packet_size: 16 * 1024,
        ..Default::default()
    };

    let mut server = PortfolioServer::new(Arc::new(Semaphore::new(MAX_CONNECTIONS)));
    eprintln!("portfolio listening on {bind}");

    let serve = server.run_on_address(Arc::new(config), bind.as_str());
    tokio::select! {
        res = serve => {
            res.map_err(|e| anyhow!("server stopped: {e}"))?;
        }
        _ = shutdown_signal() => {}
    }
    Ok(())
}