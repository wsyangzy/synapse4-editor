use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

pub fn write_document(path: &Path, content: &[u8], create_backup: bool) -> io::Result<()> {
    let staged = stage_write(path, |file| file.write_all(content))?;
    if create_backup {
        match fs::File::open(path) {
            Ok(mut source) => {
                let mut backup_name = path.as_os_str().to_os_string();
                backup_name.push(".bak");
                let backup = PathBuf::from(backup_name);
                stage_write(&backup, |file| io::copy(&mut source, file).map(|_| ()))?
                    .persist(backup)?;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    staged.persist(path)?;
    Ok(())
}

fn stage_write(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<NamedTempFile> {
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut staged = NamedTempFile::new_in(parent)?;
    write(staged.as_file_mut())?;
    staged.as_file().sync_all()?;
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_in_place_and_backs_up_original_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("配置.synapse4");
        let backup = dir.path().join("配置.synapse4.bak");
        fs::write(&path, "原始配置").unwrap();
        write_document(&path, "新配置".as_bytes(), true).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "新配置");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "原始配置");
        write_document(&path, b"third", true).unwrap();
        assert_eq!(fs::read_to_string(&backup).unwrap(), "新配置");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn failed_backup_preserves_original_and_removes_staged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file.synapse4");
        fs::write(&path, "original").unwrap();
        fs::create_dir(dir.path().join("file.synapse4.bak")).unwrap();
        assert!(write_document(&path, b"replacement", true).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn first_save_has_no_backup_and_export_does_not_create_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.synapse4");
        write_document(&path, b"first", true).unwrap();
        write_document(&path, b"second", false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert!(!dir.path().join("new.synapse4.bak").exists());
    }
}
