//! The folder a Claude Code child runs in: one that holds nothing.
//!
//! Claude Code lists every file under its working directory when a model turn
//! starts (`rg --files --hidden`), with its tools off as well, so a child
//! started in the temporary directory itself walked everything every program
//! had left there. The folder is one fixed name under the temporary
//! directory: it stays outside any project and the home folder, whose
//! CLAUDE.md the CLI would read, and it is the same from call to call.

use std::io;
use std::path::{Path, PathBuf};

use hide_platform::fs::private;

const NAME: &str = "hide-ai-empty";

/// The empty folder's path. A child is started in what [`ready`] makes of it.
pub(crate) fn path() -> PathBuf {
    std::env::temp_dir().join(NAME)
}

/// `cwd`, made first when it is the empty folder, which the system's cleaning
/// of the temporary directory may have taken since the last child. Where it
/// cannot be made, or the name is not this account's own folder, the child
/// runs in the temporary directory itself.
pub(crate) fn ready(cwd: &Path) -> PathBuf {
    ready_under(&std::env::temp_dir(), cwd)
}

fn ready_under(temp: &Path, cwd: &Path) -> PathBuf {
    if cwd != temp.join(NAME) || own_folder(cwd).unwrap_or(false) {
        cwd.to_owned()
    } else {
        temp.to_owned()
    }
}

/// Makes the folder unless it is there, and says whether it is a real folder
/// of this account that no other account can put a file in.
fn own_folder(path: &Path) -> io::Result<bool> {
    match private::create_dir(path) {
        Ok(()) => return Ok(true),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    Ok(std::fs::symlink_metadata(path)?.is_dir()
        && private::owned_by_current_user(path)?
        && !private::others_can_modify(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_made_and_made_again_after_a_cleaning() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join(NAME);
        assert_eq!(ready_under(temp.path(), &folder), folder);
        assert!(folder.is_dir());
        assert_eq!(ready_under(temp.path(), &folder), folder);
        std::fs::remove_dir(&folder).unwrap();
        assert_eq!(ready_under(temp.path(), &folder), folder);
        assert!(folder.is_dir());
    }

    #[test]
    fn a_name_that_is_no_folder_leaves_the_child_in_the_temporary_directory() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join(NAME);
        std::fs::write(&folder, b"").unwrap();
        assert_eq!(ready_under(temp.path(), &folder), temp.path());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_others_can_write_to_is_not_used() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join(NAME);
        std::fs::create_dir(&folder).unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(ready_under(temp.path(), &folder), temp.path());
    }

    #[test]
    fn a_folder_the_caller_chose_is_used_as_given() {
        let temp = tempfile::tempdir().unwrap();
        let chosen = temp.path().join("chosen");
        assert_eq!(ready_under(temp.path(), &chosen), chosen);
        assert!(!chosen.exists());
    }
}
