use std::path::Path;

use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfoDto {
    pub database_path: String,
    pub models_dir: String,
    pub home_dir: Option<String>,
    pub free_bytes: Option<u64>,
}

impl StorageInfoDto {
    pub fn new(
        database_path: &Path,
        models_dir: &Path,
        home_dir: Option<&Path>,
        free_bytes: Option<u64>,
    ) -> Self {
        Self {
            database_path: database_path.to_string_lossy().into_owned(),
            models_dir: models_dir.to_string_lossy().into_owned(),
            home_dir: home_dir.map(|home| home.to_string_lossy().into_owned()),
            free_bytes,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::StorageInfoDto;

    #[test]
    fn reports_both_locations_the_home_folder_and_the_free_space() {
        let database = PathBuf::from("/home/reader/.local/share/iris/library.db");
        let models = PathBuf::from("/home/reader/.local/share/iris/models");
        let home = PathBuf::from("/home/reader");

        let info = StorageInfoDto::new(&database, &models, Some(&home), Some(42));

        assert_eq!(
            info,
            StorageInfoDto {
                database_path: "/home/reader/.local/share/iris/library.db".to_owned(),
                models_dir: "/home/reader/.local/share/iris/models".to_owned(),
                home_dir: Some("/home/reader".to_owned()),
                free_bytes: Some(42),
            }
        );
    }

    #[test]
    fn leaves_unknown_home_and_free_space_empty() {
        let info = StorageInfoDto::new(
            &PathBuf::from("library.db"),
            &PathBuf::from("models"),
            None,
            None,
        );

        assert_eq!(info.home_dir, None);
        assert_eq!(info.free_bytes, None);
    }
}
