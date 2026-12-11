use crate::{
    KvsError, Result,
    commons::{GetResponse, RemoveResponse, Request, SetResponse, read_msg, write_msg},
};
use std::{
    io::{BufReader, BufWriter},
    net::{TcpStream, ToSocketAddrs},
};

/// Key value store client
pub struct KvsClient {
    reader: BufReader<TcpStream>,
    writer: BufWriter<TcpStream>,
}

impl KvsClient {
    /// Connect to `addr` to access `KvsServer`.
    pub fn connect<A: ToSocketAddrs>(addr: A) -> Result<Self> {
        let stream = TcpStream::connect(addr)?;

        let tcp_writer = BufWriter::new(stream.try_clone()?);
        let tcp_reader = BufReader::new(stream);

        Ok(KvsClient {
            reader: tcp_reader,
            writer: tcp_writer,
        })
    }

    /// Get the value of a given key from the server.
    pub fn get(mut self, key: String) -> Result<Option<String>> {
        write_msg(&mut self.writer, &Request::Get { key })?;
        match read_msg::<_, GetResponse>(&mut self.reader)? {
            GetResponse::Ok(value) => Ok(value),
            GetResponse::Err(msg) => Err(KvsError::Unexpected(msg)),
        }
    }

    /// Set the value of a string key in the server.
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        write_msg(&mut self.writer, &Request::Set { key, value })?;
        match read_msg::<_, SetResponse>(&mut self.reader)? {
            SetResponse::Ok => Ok(()),
            SetResponse::Err(msg) => Err(KvsError::Unexpected(msg)),
        }
    }

    /// Remove a string key in the server.
    pub fn remove(&mut self, key: String) -> Result<()> {
        write_msg(&mut self.writer, &Request::Rm { key })?;
        match read_msg::<_, RemoveResponse>(&mut self.reader)? {
            RemoveResponse::Ok => Ok(()),
            RemoveResponse::Err(msg) => Err(KvsError::Unexpected(msg)),
        }
    }
}
