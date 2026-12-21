use std::env::current_dir;
use std::fmt;
use std::fs;
use std::net::SocketAddr;
use std::process::exit;
use std::str::FromStr;

use clap::Parser;
use clap::ValueEnum;
use kvs::KvStore;
use kvs::KvsEngine;
use kvs::KvsError;
use kvs::KvsError::Unexpected;
use kvs::KvsServer;
use kvs::Result;
use kvs::SledKvsEngine;
use tracing::error;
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

impl FromStr for Engine {
    type Err = KvsError;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "kvs" => Ok(Engine::kvs),
            "sled" => Ok(Engine::sled),
            _ => Err(Unexpected(format!("Unknown engine: {}", s))),
        }
    }
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Engine::kvs => write!(f, "kvs"),
            Engine::sled => write!(f, "sled"),
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match current_engine()? {
        Some(engine) => {
            if engine != cli.engine {
                error!("Wrong engine!");
                return Err(KvsError::Unexpected(format!(
                    "Wrong engine, only {} can be used",
                    engine
                )));
            }
        }
        None => {
            let engine_path = current_dir()?.join("engine");
            fs::write(&engine_path, cli.engine.to_string())?;
        }
    };

    run(cli)
}

fn run(cli: Cli) -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(true)
        .with_thread_names(true)
        .init();
    log_startup(&cli);

    match cli.engine {
        Engine::kvs => run_with_engine(KvStore::open(current_dir()?)?, cli.addr),
        Engine::sled => run_with_engine(SledKvsEngine::open(current_dir()?)?, cli.addr),
    }
}

fn run_with_engine<E: KvsEngine>(engine: E, addr: SocketAddr) -> Result<()> {
    let server = KvsServer::new(engine);
    server.run(&addr)
}

fn log_startup(cli: &Cli) {
    info!("Server version: {}", env!("CARGO_PKG_VERSION"));
    info!("Server configuration:");
    info!("  IP address: {}", cli.addr);
    info!("  Storage engine: {:?}", cli.engine);
}

fn current_engine() -> Result<Option<Engine>> {
    let engine = current_dir()?.join("engine");
    if !engine.exists() {
        return Ok(None);
    }

    match fs::read_to_string(engine)?.parse() {
        Ok(engine) => Ok(Some(engine)),
        Err(e) => Err(KvsError::Unexpected(format!(
            "The content of engine file is invalid: {}",
            e
        ))),
    }
}
