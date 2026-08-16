use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;

#[derive(Parser)]
#[command(name = "junction0-busd")]
#[command(about = "Junction0 Unified System Bus")]
#[command(version = "0.1.0")]
struct Cli {
    #[arg(short, long, default_value = "9553")]
    port: u16,

    #[arg(long)]
    init: bool,

    #[arg(long)]
    status: bool,
}

struct BusCore {
    shutdown_tx: broadcast::Sender<()>,
}

impl BusCore {
    fn new() -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self { shutdown_tx }
    }
}

async fn handle_client(stream: TcpStream) -> Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    writer
        .write_all(b"Junction0 Bus v0.1.0\n")
        .await?;

    while let Some(line) = lines.next_line().await? {
        let response = match line.trim() {
            "ping" => "pong\n".to_string(),
            "version" => "0.1.0\n".to_string(),
            "status" => "running\n".to_string(),
            "help" => "commands: ping, version, status, quit\n".to_string(),
            "quit" => {
                writer.write_all(b"bye\n").await?;
                break;
            }
            _ => "unknown command\n".to_string(),
        };
        writer.write_all(response.as_bytes()).await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    if cli.status {
        println!("junction0-busd: checking status...");
        match tokio::net::TcpStream::connect(format!("127.0.0.1:{}", cli.port)).await {
            Ok(_) => {
                println!("STATUS: running (port {} responding)", cli.port);
                std::process::exit(0);
            }
            Err(_) => {
                println!("STATUS: not running");
                std::process::exit(1);
            }
        }
    }

    if cli.init {
        tracing::info!("Initializing Junction0 Bus on port {}", cli.port);
    }

    let bus = Arc::new(BusCore::new());
    let listener = TcpListener::bind(format!("0.0.0.0:{}", cli.port)).await?;
    tracing::info!("Junction0 Bus listening on port {}", cli.port);

    println!("junction0-busd v0.1.0 started on port {}", cli.port);

    loop {
        let (stream, addr) = listener.accept().await?;
        tracing::debug!("Connection from {}", addr);

        tokio::spawn(async move {
            if let Err(e) = handle_client(stream).await {
                tracing::error!("Client error: {}", e);
            }
        });
    }
}
