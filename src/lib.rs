//! A simple key/value store.

#![deny(missing_docs)]

pub use error::{KvError, Result};
pub use kv::KvStore;

mod error;
mod kv;
