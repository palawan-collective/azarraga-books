#![forbid(unsafe_code)]
//! Azarraga Books server entry point: PostgreSQL only, migrations at
//! start, optional bootstrap owner, then the Axum router.

use azarraga_server::{api, state};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,azarraga_server=debug".into()),
        )
        .init();

    let cfg = state::Config::from_env();
    let pool = sqlx::postgres::PgPool::connect(&cfg.database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    state::bootstrap_owner(&pool, &cfg).await?;

    let listen_addr = cfg.listen_addr.clone();
    let st = state::AppState::new(pool, cfg);
    let app = api::router(st);

    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;
    tracing::info!("azarraga-server listening on {listen_addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
