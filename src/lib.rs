//! In-memory key-value store crate.
//!
//! Provides [`KvStore`], a lightweight wrapper around [`std::collections::HashMap`]
//! for storing and retrieving owned `String` pairs.

#![deny(missing_docs)]
use std::collections::HashMap;

/// An in-memory key-value store backed by a [`HashMap`].
///
/// Both keys and values are owned [`String`]s. Operations such as [`set`](Self::set),
/// [`get`](Self::get), and [`remove`](Self::remove) work by value rather than by reference,
/// which simplifies ownership at call sites at the cost of extra allocations or clones.
pub struct KvStore {
    map: HashMap<String, String>,
}

impl Default for KvStore {
    fn default() -> Self {
        Self::new()
    }
}

impl KvStore {
    /// Creates an empty [`KvStore`] with no initial entries.
    ///
    /// # Examples
    ///
    /// ```
    ///# use kvs::KvStore;
    /// let store = KvStore::new();
    /// assert_eq!(store.get("missing".to_string()), None);
    /// ```
    pub fn new() -> KvStore {
        KvStore {
            map: HashMap::new(),
        }
    }

    /// Inserts a key-value pair into the store.
    ///
    /// If `key` already exists, its previous value is overwritten and discarded.
    ///
    /// # Examples
    ///
    /// ```
    ///# use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("greeting".to_string(), "hello".to_string());
    /// assert_eq!(store.get("greeting".to_string()), Some("hello".to_string()));
    /// ```
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Returns a cloned copy of the value associated with `key`, or `None` if absent.
    ///
    /// Because the store retains ownership of its entries, the matching value is cloned
    /// before being returned.
    ///
    /// # Examples
    ///
    /// ```
    ///# use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("host".to_string(), "localhost".to_string());
    ///
    /// assert_eq!(store.get("host".to_string()), Some("localhost".to_string()));
    /// assert_eq!(store.get("port".to_string()), None);
    /// ```
    pub fn get(&self, key: String) -> Option<String> {
        self.map.get(&key).cloned()
    }

    /// Removes `key` from the store if present.
    ///
    /// Does nothing if `key` does not exist in the store.
    ///
    /// # Examples
    ///
    /// ```
    ///# use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("temp".to_string(), "value".to_string());
    /// store.remove("temp".to_string());
    ///
    /// assert_eq!(store.get("temp".to_string()), None);
    /// ```
    pub fn remove(&mut self, key: String) {
        self.map.remove(&key);
    }
}
