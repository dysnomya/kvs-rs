//! A simple key/value store.

#![deny(missing_docs)]

pub use client::KvsClient;
pub use engines::{KvStore, KvsEngine, SledKvsEngine};
pub use error::{KvsError, Result};
pub use server::KvsServer;

mod client;
mod commons;
mod engines;
mod error;
mod server;
