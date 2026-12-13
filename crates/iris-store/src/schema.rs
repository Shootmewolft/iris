use std::time::Duration;

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::error::StoreFailure;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const JOURNAL_MODE_PRAGMA: &str = "journal_mode";
const WAL_JOURNAL_MODE: &str = "WAL";
const FOREIGN_KEYS_PRAGMA: &str = "foreign_keys";

const MIGRATION_STEPS: &[M<'static>] = &[
    M::up(include_str!("migrations/0001_initial.sql")),
    M::up(include_str!("migrations/0002_study.sql")),
    M::up(include_str!("migrations/0003_retired_ids.sql")),
    M::up(include_str!("migrations/0004_section_condition.sql")),
    M::up(include_str!("migrations/0005_ocr_confidence.sql")),
];
const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATION_STEPS);
const USER_VERSION_PRAGMA: &str = "user_version";

pub(crate) fn is_from_newer_version(connection: &Connection) -> bool {
    connection
        .pragma_query_value(None, USER_VERSION_PRAGMA, |row| row.get::<_, i64>(0))
        .is_ok_and(|version| {
            usize::try_from(version).is_ok_and(|version| version > MIGRATION_STEPS.len())
        })
}

pub(crate) fn prepare(connection: &mut Connection) -> Result<(), StoreFailure> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection.pragma_update_and_check(None, JOURNAL_MODE_PRAGMA, WAL_JOURNAL_MODE, |row| {
        row.get::<_, String>(0)
    })?;
    connection.pragma_update(None, FOREIGN_KEYS_PRAGMA, true)?;
    MIGRATIONS.to_latest(connection)?;
    crate::search_index::backfill(connection)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::MIGRATIONS;

    #[test]
    fn migrations_are_valid() {
        assert!(MIGRATIONS.validate().is_ok());
    }
}
