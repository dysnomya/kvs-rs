use std::net::SocketAddr;

use clap::Parser;
use clap::ValueEnum;
use kvs::KvStore;
use kvs::KvsServer;
use kvs::Result;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(
    name = env!("CARGO_PKG_NAME"),
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = env!("CARGO_PKG_DESCRIPTION"),
)]
struct Cli {
    #[arg(long, value_name = "IP-PORT", default_value = "127.0.0.1:4000")]
    addr: SocketAddr,

    #[arg(long, value_enum, value_name = "ENGINE-NAME", default_value_t = Engine::kvs)]
    engine: Engine,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
enum Engine {
    kvs,
    sled,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(true)
        .with_thread_names(true)
        .init();
    log_startup(&cli);

    let engine = match cli.engine {
        Engine::kvs => KvStore::open(".")?,
        Engine::sled => todo!(),
    };
    let server = KvsServer::new(engine);
    server.run(&cli.addr)?;

    Ok(())
}

fn log_startup(cli: &Cli) {
    info!("Server version: {}", env!("CARGO_PKG_VERSION"));
    info!("Server configuration:");
    info!("  IP address: {}", cli.addr);
    info!("  Storage engine: {:?}", cli.engine);
}
