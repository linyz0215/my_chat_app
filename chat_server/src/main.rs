use anyhow::Result;
use chat_server::{AppConfig, get_router};
use tokio::net::TcpListener;
use tracing::{info, level_filters::LevelFilter};
use tracing_subscriber::{Layer as _, fmt::Layer, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    let layer = Layer::new().with_filter(LevelFilter::INFO);
    tracing_subscriber::registry().with(layer).init();
    let config = AppConfig::load()?;
    let addr = format!("0.0.0.0:{}", config.server.port.clone());
    let listener = TcpListener::bind(addr).await?;
    info!("Server is running on {}", config.server.port.clone() );
    let router = get_router(config).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
