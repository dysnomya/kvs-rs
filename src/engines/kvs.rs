use crate::{KvsEngine, KvsError, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

const COMPACTION_THRESHOLD: u64 = 1024;

/// An in-memory key-value store backed by a [`HashMap`].
pub struct KvStore {
    path: PathBuf,
    map: HashMap<String, u64>,
    writer: BufWriter<File>,
    reader: BufReader<File>,
    uncompacted: u64,
}

impl KvStore {
    /// Open the KvStore at a given path. Return the KvStore.
    pub fn open(path: impl Into<PathBuf>) -> Result<KvStore> {
        let log_path: PathBuf = path.into().join("kvs.log");
        let (mut reader, writer) = open_log_handles(&log_path)?;

        let mut map = HashMap::new();
        let uncompacted: u64 = load(&mut reader, &mut map)?;

        Ok(KvStore {
            path: log_path,
            map: map,
            writer: writer,
            reader: reader,
            uncompacted: uncompacted,
        })
    }

    fn maybe_compact(&mut self) -> Result<()> {
        if self.uncompacted >= COMPACTION_THRESHOLD {
            self.compact()?;
        }
        Ok(())
    }

    fn compact(&mut self) -> Result<()> {
        self.writer.flush()?;

        let temp_path = self.path.with_extension("compact");
        let temp_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&temp_path)?;

        let mut new_map: HashMap<String, u64> = HashMap::with_capacity(self.map.len());
        let mut new_writer = BufWriter::new(temp_file.try_clone()?);

        for (key, &old_pos) in &self.map {
            let value = Self::read_value_at(&mut self.reader, old_pos)?.unwrap();
            let command = Command::Set {
                key: key.clone(),
                value: value,
            };

            let index = Self::write_at_end(&mut new_writer, &command)?;
            new_map.insert(key.clone(), index);
        }

        new_writer.flush()?;
        drop(new_writer);
        temp_file.sync_all()?;
        drop(temp_file);

        fs::rename(&temp_path, &self.path)?;

        let (reader, writer) = open_log_handles(&self.path)?;

        self.map = new_map;
        self.writer = writer;
        self.reader = reader;
        self.uncompacted = 0;

        Ok(())
    }

    fn read_value_at(reader: &mut BufReader<File>, pos: u64) -> Result<Option<String>> {
        reader.seek(SeekFrom::Start(pos))?;
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line)?;

        if bytes_read == 0 {
            return Ok(None);
        }

        let command: Command = serde_json::from_str(&line)?;
        match command {
            Command::Set { value, .. } => Ok(Some(value)),
            Command::Rm { .. } => {
                Err(KvsError::Unexpected("should not read rm".to_string()).into())
            }
        }
    }

    fn write_at_end(writer: &mut BufWriter<File>, command: &Command) -> Result<u64> {
        let start_position = writer.stream_position()?;
        let command = serde_json::to_string(command)?;
        writeln!(writer, "{command}")?;
        writer.flush()?;
        Ok(start_position)
    }
}

impl KvsEngine for KvStore {
    /// Set the value of a string key to a string.
    /// Return an error if the value is not written successfully.
    fn set(&mut self, key: String, value: String) -> Result<()> {
        let command = Command::Set {
            key: key.clone(),
            value,
        };
        let start_position = Self::write_at_end(&mut self.writer, &command)?;

        if self.map.insert(key, start_position).is_some() {
            self.uncompacted += 1;
        };

        self.maybe_compact()?;

        Ok(())
    }

    /// Get the string value of a string key.
    /// If the key does not exist, return None.
    /// Return an error if the value is not read successfully.
    fn get(&mut self, key: String) -> Result<Option<String>> {
        let Some(index) = self.map.get(&key) else {
            return Ok(None);
        };

        Self::read_value_at(&mut self.reader, *index)
    }

    /// Remove a given key.
    /// Return an error if the key does not exist or is not removed successfully.
    fn remove(&mut self, key: String) -> Result<()> {
        if !self.map.contains_key(&key) {
            return Err(KvsError::KeyNotFound);
        }

        let command = Command::Rm { key: key.clone() };
        Self::write_at_end(&mut self.writer, &command)?;

        if self.map.remove(&key).is_some() {
            self.uncompacted += 2;
        };

        self.maybe_compact()?;

        Ok(())
    }
}

fn load(reader: &mut BufReader<File>, map: &mut HashMap<String, u64>) -> Result<u64> {
    let mut lines: u64 = 0;
    reader.seek(SeekFrom::Start(0))?;

    loop {
        let pos = reader.stream_position()?;

        let mut line = String::new();

        let size = reader.read_line(&mut line)?;
        if size == 0 {
            break;
        } else {
            lines += 1;
        }
        let command: Command = serde_json::from_str(&line)?;

        match command {
            Command::Set { key, .. } => {
                map.insert(key, pos);
            }
            Command::Rm { key } => {
                map.remove(&key);
            }
        }
    }

    Ok(lines)
}

fn open_log_handles(path: &Path) -> Result<(BufReader<File>, BufWriter<File>)> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .append(true)
        .open(path)?;

    let reader = BufReader::new(file.try_clone()?);
    let writer = BufWriter::new(file);
    Ok((reader, writer))
}

#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Set { key: String, value: String },
    Rm { key: String },
}
