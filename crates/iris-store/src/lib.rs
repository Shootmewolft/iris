pub mod backup;
mod codec;
mod documents;
mod error;
mod glossary;
pub mod image_cache;
mod notes;
mod schema;
mod search_index;
mod translations;

use std::path::Path;
use std::sync::Mutex;

use iris_domain::ports::StoreError;
use rusqlite::Connection;

use crate::error::StoreFailure;

pub struct SqliteStore {
    connection: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::prepared(Connection::open(path).map_err(StoreFailure::from)?)
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::prepared(Connection::open_in_memory().map_err(StoreFailure::from)?)
    }

    fn prepared(mut connection: Connection) -> Result<Self, StoreError> {
        schema::prepare(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn snapshot_to(&self, path: &Path) -> Result<(), StoreError> {
        let target = path.to_string_lossy().into_owned();
        self.with_connection(|connection| {
            connection.execute("VACUUM INTO ?1", [target])?;
            Ok(())
        })
    }

    fn with_connection<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, StoreFailure>,
    ) -> Result<T, StoreError> {
        let mut connection = self.connection.lock().map_err(|_| StoreError::Backend)?;
        Ok(work(&mut connection)?)
    }
}
