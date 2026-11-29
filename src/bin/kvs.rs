use clap::{Parser, Subcommand};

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
}

fn main() {
    let cli = Cli::parse();

    match cli.subcommand {
        CliSub::Set(_) => {
            eprint!("unimplemented");
            unimplemented!()
        }
        CliSub::Get(_) => {
            eprint!("unimplemented");
            unimplemented!()
        }
        CliSub::Rm(_) => {
            eprint!("unimplemented");
            unimplemented!()
        }
    }
}
