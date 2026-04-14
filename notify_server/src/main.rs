
use anyhow::Result;
use notify_server::AppConfig;
use tokio::net::TcpListener;
use tracing::{info, level_filters::LevelFilter};
use tracing_subscriber::{Layer as _, fmt::Layer, layer::SubscriberExt, util::SubscriberInitExt};


#[tokio::main]
pub async fn main() -> Result<()>{
    let layer = Layer::new().with_filter(LevelFilter::INFO);
    tracing_subscriber::registry().with(layer).init();
    let config = AppConfig::load().expect("Failed to load config");
    let addr = format!("0.0.0.0:{}", config.server.port);
    let route = notify_server::get_route(config).await?;
    let listener = TcpListener::bind(&addr).await?;
    info!("Notify server listening on {}", addr);
    axum::serve(listener, route.into_make_service()).await?;
    Ok(())
}
