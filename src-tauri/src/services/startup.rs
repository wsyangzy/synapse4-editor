use std::backtrace::Backtrace;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 1024 * 1024;

#[derive(Clone)]
pub struct StartupLog {
    file: Option<Arc<Mutex<File>>>,
}

impl StartupLog {
    pub fn initialize() -> Self {
        let fallback = std::env::temp_dir().join("io.synapse4.editor").join("logs");
        let directory = std::env::var_os("LOCALAPPDATA")
            .map(|path| Path::new(&path).join("io.synapse4.editor").join("logs"))
            .unwrap_or_else(|| fallback.clone());
        let file = open_log(&directory).or_else(|_| open_log(&fallback));
        let log = Self {
            file: file.ok().map(|file| Arc::new(Mutex::new(file))),
        };

        let previous_hook = std::panic::take_hook();
        let panic_log = log.clone();
        std::panic::set_hook(Box::new(move |info| {
            panic_log.record(&format!("panic: {info}\n{}", Backtrace::force_capture()));
            previous_hook(info);
        }));

        log.record(&format!(
            "starting version={} platform={}/{} executable={:?}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            std::env::current_exe(),
        ));
        log
    }

    pub fn record(&self, message: &str) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let entry = format!("[{timestamp}] pid={} {message}\n", std::process::id());
        if let Some(file) = &self.file {
            if let Ok(mut file) = file.lock() {
                if file.write_all(entry.as_bytes()).is_ok() {
                    let _ = file.flush();
                    return;
                }
            }
        }
        let _ = io::stderr().write_all(entry.as_bytes());
    }
}

fn open_log(directory: &Path) -> io::Result<File> {
    fs::create_dir_all(directory)?;
    let path = directory.join("startup.log");
    // Bound the file across restarts, including repeated startup failures.
    if fs::metadata(&path).is_ok_and(|metadata| metadata.len() > MAX_LOG_BYTES) {
        File::create(&path)?;
    }
    OpenOptions::new().create(true).append(true).open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_panic_details_before_the_process_exits() {
        const PROBE: &str = "SYNAPSE4_STARTUP_PANIC_PROBE";
        if std::env::var_os(PROBE).is_some() {
            let _log = StartupLog::initialize();
            panic!("startup diagnostic probe");
        }

        // Run the global panic hook in a child to isolate other tests and environment variables.
        // The test is included from different module paths by the GPUI and Tauri binaries, so
        // discover its fully-qualified name instead of hard-coding either parent module.
        let directory = tempfile::tempdir().unwrap();
        let executable = std::env::current_exe().unwrap();
        let listed = std::process::Command::new(&executable)
            .arg("--list")
            .output()
            .unwrap();
        let test_name = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .find_map(|line| {
                let name = line.split_once(": test")?.0.trim();
                name.ends_with("persists_panic_details_before_the_process_exits")
                    .then_some(name.to_owned())
            })
            .expect("panic probe test must be listed");
        let output = std::process::Command::new(executable)
            .args(["--exact", &test_name])
            .env(PROBE, "1")
            .env("LOCALAPPDATA", directory.path())
            .output()
            .unwrap();
        assert!(!output.status.success());
        let content =
            fs::read_to_string(directory.path().join("io.synapse4.editor/logs/startup.log"))
                .unwrap();
        assert!(content.contains("panic:"));
        assert!(content.contains("startup diagnostic probe"));
        assert!(
            content.contains("0:"),
            "missing captured backtrace: {content}"
        );
    }

    #[test]
    fn appends_diagnostics_across_restarts_and_bounds_the_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("startup.log");
        fs::write(&path, "previous startup\n").unwrap();
        let log = StartupLog {
            file: Some(Arc::new(Mutex::new(open_log(directory.path()).unwrap()))),
        };
        log.record("WebView2 probe failed");
        log.clone().record("application build failed");
        drop(log);
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("previous startup\n"));
        assert!(content.contains("WebView2 probe failed"));
        assert!(content.contains("application build failed"));

        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(MAX_LOG_BYTES + 1)
            .unwrap();
        drop(open_log(directory.path()).unwrap());
        assert_eq!(fs::metadata(path).unwrap().len(), 0);
    }
}
