//! What the plugins of this repository share: requests to the Herdr API
//! socket, the environment Herdr gives them, their files (atomic writes,
//! locks, settings), the programs they start, the number format, the links
//! plugin's settings, and the sidebar's settings and totals, which the
//! menu reads too.

mod format;
pub mod links;
pub mod process;
pub mod sidebar;
mod socket;
#[cfg(any(test, feature = "test-support"))]
mod temp_dir;

pub use format::{MemoryUnit, NumberFormat};
pub use socket::{Error, request, request_field, set_deadline};
#[cfg(any(test, feature = "test-support"))]
pub use temp_dir::TempDir;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What `pane.process_info` tells of a pane's processes.
#[derive(Debug, Default, Deserialize)]
pub struct ProcessInfo {
    /// The pane's shell.
    #[serde(default)]
    pub shell_pid: Option<u32>,
    /// What runs in the foreground of the pane; `None` when Herdr does not say.
    #[serde(default)]
    pub foreground_processes: Option<Vec<Process>>,
}

/// A process of a pane.
#[derive(Debug, Deserialize)]
pub struct Process {
    #[serde(default)]
    pub name: String,
}

/// `data` of the event a hook's command runs for (`HERDR_PLUGIN_EVENT_JSON`):
/// Herdr gives the event as its socket sends it, `{"event": …, "data": …}`.
pub fn event_data() -> Option<serde_json::Value> {
    data_of(&std::env::var(env::EVENT_JSON).ok()?)
}

/// The pane of that event, `data.pane` (`pane.created`, `pane.updated`).
pub fn event_pane<T: DeserializeOwned>() -> Option<T> {
    pane_of(event_data()?)
}

/// `data` of the event `json`.
fn data_of(json: &str) -> Option<serde_json::Value> {
    let mut event: serde_json::Value = serde_json::from_str(json).ok()?;
    Some(event.get_mut("data")?.take())
}

/// `pane` of an event's `data`.
fn pane_of<T: DeserializeOwned>(mut data: serde_json::Value) -> Option<T> {
    serde_json::from_value(data.get_mut("pane")?.take()).ok()
}

/// Asks Herdr about the processes of a pane.
pub fn process_info(pane_id: &str) -> Result<ProcessInfo, Error> {
    request_field(
        "pane.process_info",
        json!({ "pane_id": pane_id }),
        "process_info",
    )
}

/// Environment variables Herdr gives a plugin's commands.
pub mod env {
    pub const SOCKET_PATH: &str = "HERDR_SOCKET_PATH";
    pub const PLUGIN_ID: &str = "HERDR_PLUGIN_ID";
    pub const STATE_DIR: &str = "HERDR_PLUGIN_STATE_DIR";
    pub const CONFIG_DIR: &str = "HERDR_PLUGIN_CONFIG_DIR";
    pub const CONTEXT_JSON: &str = "HERDR_PLUGIN_CONTEXT_JSON";
    pub const EVENT_JSON: &str = "HERDR_PLUGIN_EVENT_JSON";
    /// The pane a plugin pane's program runs in.
    pub const PANE_ID: &str = "HERDR_PANE_ID";
    /// The workspace and the tab of a pane.
    pub const WORKSPACE_ID: &str = "HERDR_WORKSPACE_ID";
    pub const TAB_ID: &str = "HERDR_TAB_ID";
    /// The `herdr` binary that runs this session, in Herdr's panes.
    pub const BIN_PATH: &str = "HERDR_BIN_PATH";
    /// Herdr's `config.toml`, when set.
    pub const CONFIG_PATH: &str = "HERDR_CONFIG_PATH";
    /// Set in Herdr's panes; `herdr update` refuses to run where it is.
    pub const INSIDE: &str = "HERDR_ENV";
}

/// An environment variable Herdr or the plugin sets: its absence is an error.
pub fn var(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| absent(name))
}

/// The plugin's state folder.
pub fn state_dir() -> Result<PathBuf, String> {
    std::env::var_os(env::STATE_DIR)
        .map(PathBuf::from)
        .ok_or_else(|| absent(env::STATE_DIR))
}

/// The folder of the running Herdr session in this plugin's state folder,
/// created when missing (see `session_in`).
pub fn session_dir() -> Result<PathBuf, String> {
    session_in(&state_dir()?).map_err(|e| e.to_string())
}

/// The folder of the running Herdr session in `state_dir`, created when
/// missing. Herdr gives a plugin one state folder for all its sessions,
/// whose pane and tab ids start over at `w1`: what names a pane or a tab,
/// or describes the session, goes here.
pub fn session_in(state_dir: &Path) -> io::Result<PathBuf> {
    let socket = std::env::var_os(env::SOCKET_PATH);
    let dir = state_dir
        .join(SESSIONS_DIR)
        .join(session_name(socket.as_deref().map(Path::new)));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Where the sessions' folders are, in a state folder.
const SESSIONS_DIR: &str = "sessions";
/// The session `herdr` runs without `--session`.
const DEFAULT_SESSION: &str = "default";

/// A named session's socket is `…/sessions/<name>/herdr.sock`, the
/// default session's sits elsewhere.
fn session_name(socket: Option<&Path>) -> String {
    socket
        .and_then(Path::parent)
        .filter(|dir| {
            dir.parent()
                .and_then(Path::file_name)
                .is_some_and(|parent| parent == SESSIONS_DIR)
        })
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name != DEFAULT_SESSION)
        .unwrap_or_else(|| DEFAULT_SESSION.to_string())
}

/// A Herdr id (`w1:p2`) as a file name: Windows refuses `:` in one.
pub fn id_file_name(id: &str) -> String {
    id.replace(':', "-")
}

/// The plugin's config folder.
pub fn config_dir() -> Result<PathBuf, String> {
    std::env::var_os(env::CONFIG_DIR)
        .map(PathBuf::from)
        .ok_or_else(|| absent(env::CONFIG_DIR))
}

fn absent(name: &str) -> String {
    format!("{name} absent")
}

/// The state folder of the plugin `id`, beside this plugin's: Herdr gives
/// each plugin a folder named after its id, in the same place.
pub(crate) fn state_dir_of(id: &str) -> Result<PathBuf, String> {
    beside(&state_dir()?, id)
}

/// The config folder of the plugin `id`, beside this plugin's, as its
/// state folder.
pub(crate) fn config_dir_of(id: &str) -> Result<PathBuf, String> {
    beside(&config_dir()?, id)
}

/// The folder of the plugin `id` beside `mine`, a folder of this plugin's.
fn beside(mine: &Path, id: &str) -> Result<PathBuf, String> {
    let parent = mine.parent().ok_or("dossier du plugin sans parent")?;
    Ok(parent.join(id))
}

/// Milliseconds since the Unix epoch.
pub fn unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Whether the file was last written more than `age` ago. A date in the
/// future (written before the clock was set back) counts as old: otherwise
/// the file would stay young until the clock caught up.
fn is_older_than(metadata: &std::fs::Metadata, age: Duration) -> bool {
    metadata
        .modified()
        .is_ok_and(|modified| modified.elapsed().ok().is_none_or(|elapsed| elapsed > age))
}

/// Removes the files of `dir` that `matches` and that were last written
/// more than `age` ago: what a process killed midway left behind.
pub fn remove_stale(dir: &Path, age: Duration, matches: impl Fn(&str) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let stale = entry.metadata().is_ok_and(|m| is_older_than(&m, age));
        if stale && matches(&name.to_string_lossy()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Writes `bytes` to `path` through a file of this process, renamed over it:
/// a reader sees the old content or the new one, never half of it, and two
/// processes writing at once do not mix their content. A link (a settings
/// file deployed by stow or chezmoi) stays a link: the file it points to is
/// written, keeping its permissions.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let linked = std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
    // A link to nothing is replaced, as a missing file would be created.
    let target = linked
        .then(|| std::fs::canonicalize(path).ok())
        .flatten()
        .unwrap_or_else(|| path.to_path_buf());
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.partial", std::process::id()));
    let partial = target.with_file_name(name);
    std::fs::write(&partial, bytes)?;
    // On Windows, the only permission is read-only, which would keep the
    // partial file from being removed.
    let kept = if cfg!(unix) {
        std::fs::metadata(&target).map_or(Ok(()), |m| {
            std::fs::set_permissions(&partial, m.permissions())
        })
    } else {
        Ok(())
    };
    kept.and_then(|()| std::fs::rename(&partial, &target))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&partial);
        })
}

/// The name a settings file gives `value`, a choice among names (`"M"`,
/// `"bars"`): the one serde writes, so that the two never differ.
pub fn name_of<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    }
}

/// Why a settings file is not valid TOML for its plugin, short enough for
/// one line of a screen: without the names serde lists after an unknown
/// one, every setting of the file.
pub fn toml_error(error: &toml::de::Error) -> String {
    let message = error.message();
    let end = message.find(", expected one of").unwrap_or(message.len());
    message[..end].to_string()
}

/// The settings of the file `path`, named `name` in messages, as `parse`
/// reads them; the defaults when it does not exist. `Err` says why the file
/// is ignored.
pub fn read_settings<T: Default>(
    path: &Path,
    name: &str,
    parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text).map_err(|e| format!("{name} ignoré : {e}")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("{name} illisible : {e}")),
    }
}

/// A JSON file's content; `None` when it is missing or unreadable.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Writes `value` as JSON to `path`, all at once (see `write_atomic`).
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    write_atomic(path, &bytes)
}

/// A lock held by one process at a time, through the system: released when
/// dropped, or when its process ends, killed midway included. Its file stays:
/// removed, it could be locked by one process while another one creates and
/// locks a new one.
#[derive(Debug)]
pub struct Lock {
    _file: std::fs::File,
}

impl Lock {
    /// Takes the lock at `path`; `None` while another process holds it.
    pub fn take(path: &Path) -> io::Result<Option<Self>> {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(e),
        }
    }

    /// `take`, for a lock the caller can do without when there is none to
    /// take (no state folder, one that cannot be written).
    pub fn try_take(path: &Path) -> Taken {
        match Self::take(path) {
            Ok(Some(lock)) => Taken::Held(lock),
            Ok(None) => Taken::Busy,
            Err(_) => Taken::Unavailable,
        }
    }
}

/// What trying a lock gave.
#[derive(Debug)]
pub enum Taken {
    /// Held until dropped.
    Held(Lock),
    /// Another process holds it.
    Busy,
    /// No lock to take: go on without.
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_plugin_s_folder_is_beside_this_one_s() {
        let mine = Path::new("plugins").join("imsike.menu");
        assert_eq!(
            beside(&mine, "imsike.links"),
            Ok(Path::new("plugins").join("imsike.links"))
        );
        assert!(beside(Path::new(""), "imsike.links").is_err());
    }

    #[test]
    fn a_session_is_named_after_its_socket_folder() {
        let name = |path: &str| session_name(Some(Path::new(path)));
        assert_eq!(name("/home/u/.config/herdr/herdr.sock"), "default");
        assert_eq!(
            name("/home/u/.config/herdr/sessions/work/herdr.sock"),
            "work"
        );
        assert_eq!(
            name(r"C:\Users\u\AppData\Roaming\herdr\herdr.sock"),
            "default"
        );
        assert_eq!(session_name(None), "default");
    }

    #[test]
    fn writes_over_the_old_content() {
        let dir = TempDir::new("api-test").unwrap();
        let path = dir.join("sample.json");
        write_atomic(&path, b"old").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_a_link() {
        let dir = TempDir::new("api-link").unwrap();
        let (target, link) = (dir.join("dotfile.toml"), dir.join("menu.toml"));
        std::fs::write(&target, b"old").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        write_atomic(&link, b"new").unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
    }

    #[test]
    fn one_process_holds_the_lock_at_a_time() {
        let dir = TempDir::new("api-lock").unwrap();
        let path = dir.join("a.lock");
        // A file left behind does not hold the lock.
        std::fs::write(&path, "left").unwrap();
        let held = Lock::take(&path).unwrap();
        assert!(held.is_some());
        assert!(Lock::take(&path).unwrap().is_none());
        drop(held);
        assert!(Lock::take(&path).unwrap().is_some());
    }

    #[test]
    fn names_are_those_of_the_files() {
        assert_eq!(name_of(&MemoryUnit::Mo), "Mo");
        assert_eq!(name_of(&MemoryUnit::MB), "MB");
        assert_eq!(name_of(&1), "");
    }

    #[test]
    fn reads_back_what_it_wrote_as_json() {
        let dir = TempDir::new("api-json").unwrap();
        let path = dir.join("a.json");
        write_json(&path, &vec![1, 2]).unwrap();
        assert_eq!(read_json::<Vec<u32>>(&path), Some(vec![1, 2]));
        assert_eq!(read_json::<Vec<u32>>(&dir.join("none.json")), None);
    }

    #[test]
    fn removes_only_old_matching_files() {
        let dir = TempDir::new("api-stale").unwrap();
        std::fs::write(dir.join("a.partial"), "").unwrap();
        std::fs::write(dir.join("keep.json"), "").unwrap();
        // Nothing is old enough yet.
        remove_stale(&dir, Duration::from_secs(60), |n| n.ends_with(".partial"));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::thread::sleep(Duration::from_millis(20));
        remove_stale(&dir, Duration::ZERO, |n| n.ends_with(".partial"));
        let left: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, ["keep.json"]);
    }

    /// As Herdr 0.9.5 gives them: its socket's event envelope.
    #[test]
    fn an_event_s_data_and_pane_are_read_from_its_envelope() {
        let created =
            r#"{"event":"pane.created","data":{"type":"pane_created","pane":{"pane_id":"p1"}}}"#;
        let data = data_of(created).unwrap();
        let pane: serde_json::Value = pane_of(data).unwrap();
        assert_eq!(pane["pane_id"], "p1");
        let closed = r#"{"event":"pane.closed","data":{"type":"pane_closed","pane_id":"p1","workspace_id":"w1"}}"#;
        let data = data_of(closed).unwrap();
        assert_eq!(data["workspace_id"], "w1");
        assert_eq!(pane_of::<serde_json::Value>(data), None);
        assert_eq!(data_of(r#"{"pane_id":"p1"}"#), None);
    }
}
