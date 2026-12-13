use std::path::{Path, PathBuf};

use iris_hardware::disk::{MountSpace, free_space_at};

const ROOT_FREE: u64 = 100;
const HOME_FREE: u64 = 200;

fn mounts() -> Vec<MountSpace> {
    vec![
        MountSpace {
            mount_point: PathBuf::from("/"),
            available_bytes: ROOT_FREE,
        },
        MountSpace {
            mount_point: PathBuf::from("/home"),
            available_bytes: HOME_FREE,
        },
    ]
}

#[test]
fn free_space_comes_from_the_deepest_mount_containing_the_path() {
    assert_eq!(
        free_space_at(
            Path::new("/home/reader/.local/share/iris/models"),
            &mounts()
        ),
        Some(HOME_FREE)
    );
}

#[test]
fn path_outside_nested_mounts_uses_root() {
    assert_eq!(
        free_space_at(Path::new("/var/lib/iris"), &mounts()),
        Some(ROOT_FREE)
    );
}

#[test]
fn mount_prefix_must_match_whole_path_components() {
    assert_eq!(
        free_space_at(Path::new("/homework/models"), &mounts()),
        Some(ROOT_FREE)
    );
}

#[test]
fn no_matching_mount_is_unknown() {
    assert_eq!(free_space_at(Path::new("relative/models"), &mounts()), None);
}
