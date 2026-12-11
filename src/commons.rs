use std::io::{self, BufReader, BufWriter, Read, Result, Write};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum Request {
    Get { key: String },
    Set { key: String, value: String },
    Rm { key: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum GetResponse {
    Ok(Option<String>),
    Err(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum SetResponse {
    Ok,
    Err(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum RemoveResponse {
    Ok,
    Err(String),
}

pub fn write_msg<W: Write, T: Serialize>(writer: &mut BufWriter<W>, msg: &T) -> Result<()> {
    ciborium::into_writer(msg, &mut *writer).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ciborium encode: {e:?}"),
        )
    })?;
    writer.flush()?;
    Ok(())
}

pub fn read_msg<R: Read, T: for<'de> Deserialize<'de>>(reader: &mut BufReader<R>) -> io::Result<T> {
    ciborium::de::from_reader(reader).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ciborium decode: {e:?}"),
        )
    })
}
