use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use kvs::{KvsClient, Result};

/// Set the value of a string key to a string
#[derive(Parser, Debug)]
struct Set {
    key: String,
    value: String,
}

/// Get the string value of a given string key
#[derive(Parser, Debug)]
struct Get {
    key: String,
}

/// Remove a given key
#[derive(Parser, Debug)]
struct Rm {
    key: String,
}

#[derive(Debug, Subcommand)]
enum CliSub {
    Set(Set),
    Get(Get),
    Rm(Rm),
}

#[derive(Parser, Debug)]
#[command(
    name = env!("CARGO_PKG_NAME"),
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = env!("CARGO_PKG_DESCRIPTION"),
    help_template = "{name} {version}\n{author-with-newline}{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}"
)]
struct Cli {
    #[command(subcommand)]
    subcommand: CliSub,

    #[arg(
        long,
        global = true,
        value_name = "IP-PORT",
        default_value = "127.0.0.1:4000"
    )]
    addr: SocketAddr,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut client = KvsClient::connect(cli.addr)?;

    match cli.subcommand {
        CliSub::Set(Set { key, value }) => {
            client.set(key, value).expect("set succeeds");
        }
        CliSub::Get(Get { key }) => match client.get(key)? {
            Some(val) => println!("{val}"),
            None => println!("Key not found"),
        },
        CliSub::Rm(Rm { key }) => {
            if let Err(err) = client.remove(key) {
                println!("{err}");
                return Err(err);
            }
        }
    }

    Ok(())
}
