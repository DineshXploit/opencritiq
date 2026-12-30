use event_stream::EventBus;
use mcp_server::{run_http_server, run_stdio_server};
use opencritiq_core::{AppConfig, SessionManager};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("stdio");

    let config = AppConfig::load();
    let events = EventBus::default();
    let manager = SessionManager::new(events);

    match mode {
        "http" => {
            tracing_subscriber::fmt::init();
            run_http_server(manager, config.clone(), config.mcp_http_port).await
        }
        _ => run_stdio_server(manager, config).await,
    }
}
