use std::fmt::Display;
use std::io::BufReader;
use std::io::BufWriter;
use std::net::TcpListener;
use std::net::TcpStream;
use std::net::ToSocketAddrs;

use serde::Serialize;
use tracing::debug;
use tracing::error;
use tracing::info;
use tracing::trace;
use tracing::warn;

use crate::KvsEngine;
use crate::Result;
use crate::commons::GetResponse;
use crate::commons::RemoveResponse;
use crate::commons::Request;
use crate::commons::SetResponse;
use crate::commons::read_msg;
use crate::commons::write_msg;

/// The server of a key value store.
pub struct KvsServer<E: KvsEngine> {
    engine: E,
}

impl<E: KvsEngine> KvsServer<E> {
    /// Create a `KvsServer` with a given storage engine.
    pub fn new(engine: E) -> Self {
        KvsServer { engine }
    }

    /// Run the server listening on the given address
    pub fn run<A: ToSocketAddrs + Display>(mut self, addr: &A) -> Result<()> {
        let listener = TcpListener::bind(addr)?;
        let local_addr = listener.local_addr()?;
        info!(
            addr = %local_addr,
            requested_addr = %addr,
            "TCP server listening"
        );

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    if let Err(e) = self.handle_connection(stream) {
                        error!(error = %e, "Error on serving client")
                    }
                }
                Err(err) => {
                    warn!(error = %err, "failed to accept TCP connection")
                }
            }
        }

        Ok(())
    }

    fn handle_connection(&mut self, stream: TcpStream) -> Result<()> {
        let peer_addr = stream.peer_addr()?;
        debug!(%peer_addr, "accepted TCP connection");

        let mut writer = BufWriter::new(stream.try_clone()?);
        let mut reader = BufReader::new(stream);

        let req: Request = read_msg(&mut reader)?;
        trace!(%peer_addr, ?req, "received request");

        match req {
            Request::Get { key } => {
                let resp = match self.engine.get(key) {
                    Ok(value) => GetResponse::Ok(value),
                    Err(err) => GetResponse::Err(err.to_string()),
                };
                write_msg(&mut writer, &resp)?;
            }
            Request::Set { key, value } => {
                let resp = match self.engine.set(key, value) {
                    Ok(()) => SetResponse::Ok,
                    Err(err) => SetResponse::Err(err.to_string()),
                };
                write_msg(&mut writer, &resp)?;
            }
            Request::Rm { key } => {
                let resp = match self.engine.remove(key) {
                    Ok(()) => RemoveResponse::Ok,
                    Err(err) => RemoveResponse::Err(err.to_string()),
                };

                error!("{resp:?}");
                write_msg(&mut writer, &resp)?;
            }
        };

        Ok(())
    }
}
