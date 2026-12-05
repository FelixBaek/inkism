//! Markdown mirror: an always-current, read-only copy of the library as plain
//! `.md` files that other tools and AI agents can read. The database stays
//! authoritative; nothing in the folder is ever read back into the library.
//!
//! Layout: `<folder>/<notebook path>/<title>.md` with YAML front matter,
//! attachments under `_attachments/`, and `.inkism-mirror.json` recording what
//! this module wrote. Only files listed there are ever replaced or removed, and
//! a listed file someone edited is kept under a new name first. Trashed and
//! locked notes are never written. The copy is not encrypted.
//!
//! The folder comes from a host-side picker, never from the renderer.

use crate::gate::{self, SessionGate};
use crate::portable::{asset_id, digest, iso, note_links, yaml, ASSET, LINK};
use crate::{Engine, Handler, Request, Response, Result, REQUEST_TIMEOUT};
use regex::Captures;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

const MANIFEST: &str = ".inkism-mirror.json";
const ASSET_DIR: &str = "_attachments";
const README: &str = "README.inkism.txt";
const TICK: Duration = Duration::from_secs(5);
/// The change feed can miss synced rows that keep an older timestamp.
const FULL_PASS: Duration = Duration::from_secs(300);
const MAX_BODY: u64 = 32 << 20;
const MAX_NAME: usize = 80;

/// `Ok(None)` = the user cancelled.
pub type FolderPicker = Box<dyn Fn() -> Result<Option<PathBuf>> + Send + Sync>;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Config {
    enabled: bool,
    folder: String,
}

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
struct Entry {
    path: String,
    revision: i64,
    updated_at: i64,
    sha256: String,
    /// Notes this one links to, so a renamed target rewrites it.
    links: Vec<String>,
    assets: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Manifest {
    version: u32,
    notes: BTreeMap<String, Entry>,
    /// Attachment ID -> path.
    attachments: BTreeMap<String, String>,
}

#[derive(Default)]
struct State {
    config: Config,
    last_sync: i64,
    notes: usize,
    error: String,
    /// What the last pass saw; an unchanged probe skips the pass.
    probe: String,
    full_pass: Option<Instant>,
}

pub struct Mirror {
    path: Option<PathBuf>,
    engine: Arc<dyn Engine>,
    gate: Option<Arc<SessionGate>>,
    picker: Option<FolderPicker>,
    state: Mutex<State>,
    /// One pass at a time: the worker and a manual sync share the folder.
    pass: Mutex<()>,
    wake: Mutex<Option<mpsc::Sender<()>>>,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let name = path.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or("file");
    let temp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let result = std::fs::File::create(&temp).and_then(|mut f| {
        f.write_all(data)?;
        f.sync_all()
    });
    let result = result.and_then(|()| std::fs::rename(&temp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    Ok(result?)
}

/// One path segment every desktop file system accepts.
fn segment(name: &str, fallback: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let mut out = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.chars().count() > MAX_NAME {
        out = out.chars().take(MAX_NAME).collect::<String>().trim_end().to_owned();
    }
    let out = out.trim_end_matches(['.', ' ']).to_owned();
    if out.is_empty() {
        return fallback.to_owned();
    }
    let stem = out.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
    if reserved || out.starts_with('.') || out.eq_ignore_ascii_case(ASSET_DIR) || out.eq_ignore_ascii_case(README) {
        return format!("_{out}");
    }
    out
}

/// Markdown link destination from `from_dir` to `to` (both `/`-separated, relative to the folder).
fn relative(from_dir: &str, to: &str) -> String {
    let from: Vec<&str> = from_dir.split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = to.split('/').collect();
    let common = from.iter().zip(to.iter().take(to.len().saturating_sub(1))).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_owned(); from.len() - common];
    parts.extend(to[common..].iter().map(|s| {
        let mut out = String::new();
        for c in s.chars() {
            match c {
                ' ' | '(' | ')' | '<' | '>' | '#' | '?' | '%' | '"' | '[' | ']' => out.push_str(&format!("%{:02X}", c as u32)),
                c => out.push(c),
            }
        }
        out
    }));
    parts.join("/")
}

/// Rich notes as readable Markdown. One-way, so constructs Markdown lacks
/// lose their styling rather than appearing as raw HTML.
fn html_to_markdown(html: &str) -> Result<String> {
    static TASK: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r#"<li[ \t\r\n][^>]*data-checked="(true|false)"[^>]*>"#).unwrap());
    static LABEL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"<label[^>]*>(?:[^<]|<[^/]|</[^l])*</label>").unwrap());
    static MARK: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^([ \t]*[-*+] )[ \t]*INKISMTASK([XO])[ \t]*").unwrap());
    // The regex crate is built without Unicode tables here, so classes are spelled out.
    // Task items: drop the checkbox widget and carry the state through as a token.
    let tagged = TASK.replace_all(html, |c: &Captures<'_>| format!("<li>INKISMTASK{} ", if &c[1] == "true" { "X" } else { "O" }));
    let tagged = if tagged.contains("INKISMTASK") { LABEL.replace_all(&tagged, "").into_owned() } else { tagged.into_owned() };
    // The token goes inside the item's first paragraph so the state stays on the bullet's line.
    static LEAD: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"<li>(INKISMTASK[XO] )[ \t\r\n]*(<div[^>]*>)?[ \t\r\n]*(<p[^>]*>)").unwrap());
    let tagged = LEAD.replace_all(&tagged, "<li>$2$3$1").into_owned();
    let options = htmd::options::Options { bullet_list_marker: htmd::options::BulletListMarker::Dash, ul_bullet_spacing: 1, ol_number_spacing: 1, ..Default::default() };
    let converter = htmd::HtmlToMarkdown::builder().options(options).skip_tags(vec!["script", "style"]).build();
    let markdown = converter.convert(&tagged).map_err(|e| format!("Markdown 변환 실패: {e}"))?;
    Ok(MARK.replace_all(&markdown, |c: &Captures<'_>| format!("{}[{}] ", &c[1], if &c[2] == "X" { "x" } else { " " })).into_owned())
}

impl Mirror {
    /// Settings beside the library (`<db>.mirror.json`); resumes mirroring if it was left on.
    pub fn start(engine: Arc<dyn Engine>, gate: Option<Arc<SessionGate>>, picker: Option<FolderPicker>) -> Arc<Mirror> {
        let path = engine.database().map(|d| {
            let mut p = d.as_os_str().to_owned();
            p.push(".mirror.json");
            PathBuf::from(p)
        });
        let mirror = Self::with_path(engine, gate, picker, path);
        let (tx, rx) = mpsc::channel::<()>();
        *mirror.wake.lock().unwrap_or_else(PoisonError::into_inner) = Some(tx);
        let weak: Weak<Mirror> = Arc::downgrade(&mirror);
        let _ = std::thread::Builder::new().name("inkism-mirror".into()).spawn(move || loop {
            match rx.recv_timeout(TICK) {
                Ok(()) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            let Some(mirror) = weak.upgrade() else { return };
            mirror.tick(false);
        });
        mirror
    }

    pub fn with_path(engine: Arc<dyn Engine>, gate: Option<Arc<SessionGate>>, picker: Option<FolderPicker>, path: Option<PathBuf>) -> Arc<Mirror> {
        let config = path.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let state = State { config, ..State::default() };
        Arc::new(Mirror { path, engine, gate, picker, state: Mutex::new(state), pass: Mutex::new(()), wake: Mutex::new(None) })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save_config(&self, config: &Config) -> Result<()> {
        let path = self.path.as_ref().ok_or("저장소 위치를 알 수 없어 설정을 저장할 수 없습니다")?;
        write_atomic(path, &serde_json::to_vec_pretty(config)?)
    }

    pub fn status(&self) -> Value {
        let s = self.lock();
        json!({"available": self.picker.is_some(), "enabled": s.config.enabled, "folder": s.config.folder,
               "last_sync": s.last_sync, "notes": s.notes, "error": s.error})
    }

    fn call(&self, request: Value) -> Result<Value> {
        let raw = self.engine.call(Instant::now() + REQUEST_TIMEOUT, request.to_string().as_bytes())?;
        let reply: Value = serde_json::from_slice(&raw)?;
        if reply["ok"] == true {
            return Ok(reply["data"].clone());
        }
        Err(reply["error"].as_str().unwrap_or("engine request failed").to_owned().into())
    }

    /// One pass if mirroring is on. `force` skips the change probe.
    pub fn tick(&self, force: bool) {
        let folder = {
            let s = self.lock();
            if !s.config.enabled || s.config.folder.is_empty() {
                return;
            }
            PathBuf::from(&s.config.folder)
        };
        let _pass = self.pass.lock().unwrap_or_else(PoisonError::into_inner);
        // A locked app writes nothing.
        let Some(_admission) = gate::enter(self.gate.as_deref()) else { return };
        let result = self.pass(&folder, force);
        let mut s = self.lock();
        match result {
            Ok(Some(count)) => {
                s.notes = count;
                s.last_sync = now_ms();
                s.error.clear();
            }
            Ok(None) => {}
            Err(e) => {
                s.error = e.to_string();
                s.probe.clear();
            }
        }
    }

    /// `Ok(None)` = nothing changed since the last pass.
    fn pass(&self, folder: &Path, force: bool) -> Result<Option<usize>> {
        let (previous, last_full) = {
            let s = self.lock();
            (s.probe.clone(), s.full_pass)
        };
        let due = last_full.is_none_or(|t| t.elapsed() >= FULL_PASS);
        let cursor = previous.split_once('\n').map(|(c, _)| c.to_owned()).unwrap_or_default();
        let notebooks = self.call(json!({"op": "notebooks"}))?;
        let stats = self.call(json!({"op": "stats"}))?;
        let fingerprint = format!("{stats}{notebooks}");
        if !force && !due && !previous.is_empty() {
            let page = self.call(json!({"op": "changes", "cursor": cursor, "limit": 1}))?;
            if page["items"].as_array().is_some_and(Vec::is_empty) && previous == format!("{cursor}\n{fingerprint}") {
                return Ok(None);
            }
        }
        let mut notes = Vec::new();
        let mut cursor = String::new();
        loop {
            let page = self.call(json!({"op": "changes", "cursor": cursor, "limit": 100}))?;
            notes.extend(page["items"].as_array().cloned().unwrap_or_default());
            cursor = page["next_cursor"].as_str().unwrap_or("").to_owned();
            if page["has_more"] != true {
                break;
            }
        }
        let count = self.write(folder, &notes, &notebooks)?;
        let mut s = self.lock();
        s.probe = format!("{cursor}\n{fingerprint}");
        s.full_pass = Some(Instant::now());
        Ok(Some(count))
    }

    fn write(&self, folder: &Path, notes: &[Value], notebooks: &Value) -> Result<usize> {
        if !folder.is_dir() {
            return Err(format!("미러 폴더를 찾을 수 없습니다: {}", folder.display()).into());
        }
        let mut manifest: Manifest = match std::fs::read(folder.join(MANIFEST)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "미러 폴더의 기록 파일을 읽을 수 없습니다")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Manifest::default(),
            Err(e) => return Err(e.into()),
        };
        manifest.version = 1;
        let visible: Vec<&Value> = notes.iter().filter(|n| n["trashed"] != true && n["locked"] != true && n["id"].is_string()).collect();
        let dirs = notebook_dirs(notebooks);
        let paths = plan(&visible, &dirs);
        let moved: BTreeSet<String> = paths
            .iter()
            .filter(|(id, path)| manifest.notes.get(**id).is_none_or(|e| &e.path != *path))
            .map(|(id, _)| (*id).to_owned())
            .chain(manifest.notes.keys().filter(|id| !paths.contains_key(id.as_str())).cloned())
            .collect();

        // Gone, hidden or moved notes leave their old file.
        let stale: Vec<String> = manifest.notes.iter().filter(|(id, e)| paths.get(id.as_str()) != Some(&e.path)).map(|(id, _)| id.clone()).collect();
        for id in stale {
            // Checked against the old owner's digest here: another note may take this path below,
            // and a file left behind would then look like someone's edit.
            let entry = &manifest.notes[&id];
            remove_owned(folder, &entry.path, &entry.sha256)?;
            manifest.notes.remove(&id);
        }

        // A pass that fails part-way still records what it wrote, or the next pass would take
        // its own files for edits.
        let written = self.write_notes(folder, &visible, &paths, &moved, &mut manifest);
        if written.is_err() {
            let _ = save_manifest(folder, &manifest);
        }
        written?;
        finish(folder, manifest)
    }

    fn write_notes(&self, folder: &Path, visible: &[&Value], paths: &BTreeMap<&str, String>, moved: &BTreeSet<String>, manifest: &mut Manifest) -> Result<()> {
        for note in visible {
            let id = note["id"].as_str().unwrap();
            let path = &paths[id];
            let current = manifest.notes.get(id).is_some_and(|e| {
                e.revision == note["revision"].as_i64().unwrap_or(-1)
                    && e.updated_at == note["updated_at"].as_i64().unwrap_or(-1)
                    && !e.links.iter().any(|l| moved.contains(l))
                    && folder.join(&e.path).is_file()
            });
            if current {
                continue;
            }
            let full = self.call(json!({"op": "get", "id": id, "max_body_bytes": MAX_BODY}))?;
            let Some(source) = full["content"].as_str() else {
                return Err(format!("본문을 읽을 수 없습니다: {}", note["title"].as_str().unwrap_or(id)).into());
            };
            let body = if full["content_format"] == "html" { html_to_markdown(source)? } else { source.to_owned() };
            let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            let links: BTreeSet<String> = LINK.captures_iter(&body).map(|c| c[2].to_owned()).collect();
            let targets: BTreeMap<String, String> = links.iter().filter_map(|l| Some((l.clone(), relative(dir, paths.get(l.as_str())?)))).collect();
            let body = note_links(&body, &targets);
            let mut assets = BTreeSet::new();
            for c in ASSET.captures_iter(&body) {
                assets.insert(asset_id(&c[2])?.to_owned());
            }
            for asset in &assets {
                if !manifest.attachments.contains_key(asset) || !folder.join(&manifest.attachments[asset]).is_file() {
                    let stored = self.export_asset(folder, asset)?;
                    manifest.attachments.insert(asset.clone(), stored);
                }
            }
            let body = ASSET.replace_all(&body, |c: &Captures<'_>| {
                let id = asset_id(&c[2]).expect("validated attachment");
                format!("{}{}", &c[1], relative(dir, &manifest.attachments[id]))
            });
            let text = format!("{}{}{}", front_matter(&full, dir), body.trim_end(), "\n");
            let target = folder.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            keep_edited(folder, path, manifest.notes.get(id).map_or("", |e| e.sha256.as_str()))?;
            write_atomic(&target, text.as_bytes())?;
            manifest.notes.insert(
                id.to_owned(),
                Entry {
                    path: path.clone(),
                    revision: note["revision"].as_i64().unwrap_or(-1),
                    updated_at: note["updated_at"].as_i64().unwrap_or(-1),
                    sha256: digest(text.as_bytes()),
                    links: links.into_iter().collect(),
                    assets: assets.into_iter().collect(),
                },
            );
        }
        Ok(())
    }

    fn export_asset(&self, folder: &Path, id: &str) -> Result<String> {
        let deadline = Instant::now() + REQUEST_TIMEOUT;
        let store = self.engine.attachments().ok_or("첨부파일 저장소가 없습니다")?;
        let meta = store.info(deadline, id)?;
        let suffix = meta.name.rsplit_once('.').map(|(_, s)| s).filter(|s| !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_alphanumeric()));
        let path = format!("{ASSET_DIR}/{id}{}", suffix.map(|s| format!(".{}", s.to_ascii_lowercase())).unwrap_or_default());
        std::fs::create_dir_all(folder.join(ASSET_DIR))?;
        let target = folder.join(&path);
        let temp = target.with_file_name(format!(".{id}.{}.tmp", std::process::id()));
        let result = (|| -> Result<()> {
            let mut file = std::fs::File::create(&temp)?;
            store.export(deadline, id, &mut file)?;
            file.sync_all()?;
            Ok(std::fs::rename(&temp, &target)?)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result.map(|()| path)
    }

    /// Asks the host for a folder and turns mirroring on. `Ok(false)` = cancelled.
    fn choose(&self) -> Result<bool> {
        let picker = self.picker.as_ref().ok_or("이 실행 환경에서는 미러 폴더를 고를 수 없습니다")?;
        let Some(folder) = picker()? else { return Ok(false) };
        if !folder.is_absolute() || !folder.is_dir() {
            return Err("미러 폴더를 찾을 수 없습니다".into());
        }
        // Never adopt a folder that holds someone else's files.
        let foreign = !folder.join(MANIFEST).is_file() && std::fs::read_dir(&folder)?.next().is_some();
        if foreign {
            return Err("빈 폴더나 이전에 쓰던 미러 폴더를 골라 주세요".into());
        }
        let config = Config { enabled: true, folder: folder.to_string_lossy().into_owned() };
        self.save_config(&config)?;
        {
            let mut s = self.lock();
            *s = State { config, ..State::default() };
        }
        self.tick(true);
        Ok(true)
    }

    fn disable(&self) -> Result<()> {
        let config = Config { enabled: false, folder: self.lock().config.folder.clone() };
        self.save_config(&config)?;
        let mut s = self.lock();
        s.config = config;
        s.error.clear();
        Ok(())
    }

    /// Asks the worker for a pass soon (after a save, say).
    pub fn wake(&self) {
        if let Some(tx) = self.wake.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            let _ = tx.send(());
        }
    }
}

/// Notebook ID -> folder path, following parents; deleted notebooks have none.
fn notebook_dirs(notebooks: &Value) -> BTreeMap<String, String> {
    let list: BTreeMap<&str, &Value> = notebooks.as_array().into_iter().flatten().filter_map(|n| Some((n["id"].as_str()?, n))).collect();
    let mut out = BTreeMap::new();
    for id in list.keys() {
        let mut parts = Vec::new();
        let mut at = Some(*id);
        // The depth bound also ends a parent cycle.
        while let Some(current) = at.filter(|_| parts.len() < 16) {
            let Some(n) = list.get(current) else { break };
            parts.push(segment(n["name"].as_str().unwrap_or(""), "폴더"));
            at = n["parent_id"].as_str();
        }
        parts.reverse();
        out.insert((*id).to_owned(), parts.join("/"));
    }
    out
}

/// Note ID -> file path. Notes that would share a path (ignoring case) all get an ID suffix,
/// so a path depends only on the current notes, not on the order they were written.
fn plan<'a>(notes: &[&'a Value], dirs: &BTreeMap<String, String>) -> BTreeMap<&'a str, String> {
    let base: Vec<(&str, String, String)> = notes
        .iter()
        .map(|n| {
            let dir = n["notebook_id"].as_str().and_then(|id| dirs.get(id)).cloned().unwrap_or_default();
            (n["id"].as_str().unwrap(), dir, segment(n["title"].as_str().unwrap_or(""), "제목 없음"))
        })
        .collect();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (_, dir, name) in &base {
        *seen.entry(format!("{dir}/{name}").to_lowercase()).or_default() += 1;
    }
    base.into_iter()
        .map(|(id, dir, name)| {
            let shared = seen[&format!("{dir}/{name}").to_lowercase()] > 1;
            let name = if shared { format!("{name} ({})", &id[..id.len().min(8)]) } else { name };
            (id, if dir.is_empty() { format!("{name}.md") } else { format!("{dir}/{name}.md") })
        })
        .collect()
}

fn front_matter(note: &Value, dir: &str) -> String {
    let mut out = format!(
        "---\nid: {}\ntitle: {}\ntags: {}\n",
        yaml(&note["id"]),
        yaml(&note["title"]),
        yaml(note.get("tags").filter(|t| t.is_array()).unwrap_or(&json!([])))
    );
    if !dir.is_empty() {
        out += &format!("notebook: {}\n", yaml(&json!(dir)));
    }
    out += &format!("created: {}\nupdated: {}\n", yaml(&iso(&note["created_at"])), yaml(&iso(&note["updated_at"])));
    for flag in ["favorite", "pinned", "archived"] {
        if note[flag] == true {
            out += &format!("{flag}: true\n");
        }
    }
    out + "---\n\n"
}

/// A mirrored file someone changed is kept beside the original before it is replaced.
/// Drops attachments no note uses, then records the pass.
fn finish(folder: &Path, mut manifest: Manifest) -> Result<usize> {
    let used: BTreeSet<&String> = manifest.notes.values().flat_map(|e| e.assets.iter()).collect();
    let unused: Vec<String> = manifest.attachments.keys().filter(|id| !used.contains(id)).cloned().collect();
    for id in unused {
        let path = manifest.attachments.remove(&id).unwrap();
        let _ = std::fs::remove_file(folder.join(&path));
    }
    let _ = std::fs::remove_dir(folder.join(ASSET_DIR));
    let readme = folder.join(README);
    if !readme.exists() {
        write_atomic(&readme, "Inkism Markdown 미러\n\n이 폴더는 Inkism이 자동으로 쓰는 읽기 전용 사본입니다. 다른 도구와 AI가 노트를 읽는 용도입니다.\n여기서 고친 내용은 Inkism에 반영되지 않습니다. 고친 파일은 다음 갱신 때 '(수정본 …)' 이름으로 따로 남고 원래 이름에는 Inkism의 내용이 다시 쓰입니다.\n지운 노트와 잠긴 노트는 쓰지 않습니다. 서식 노트는 Markdown으로 바꿔 쓰므로 일부 서식은 빠집니다.\n이 폴더는 암호화되지 않습니다.\n".as_bytes())?;
    }
    save_manifest(folder, &manifest)?;
    Ok(manifest.notes.len())
}

fn save_manifest(folder: &Path, manifest: &Manifest) -> Result<()> {
    write_atomic(&folder.join(MANIFEST), &serde_json::to_vec_pretty(manifest)?)
}

fn keep_edited(folder: &Path, path: &str, written: &str) -> Result<()> {
    let target = folder.join(path);
    let Ok(bytes) = std::fs::read(&target) else { return Ok(()) };
    if !written.is_empty() && digest(&bytes) == written {
        return Ok(());
    }
    let stem = target.file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("note").to_owned();
    for n in 0..1000 {
        let stamp = iso(&json!(now_ms())).as_str().unwrap_or("").replace([':', '.'], "-");
        let copy = target.with_file_name(format!("{stem} (수정본 {stamp}{}).md", if n == 0 { String::new() } else { format!(" {n}") }));
        if !copy.exists() {
            return Ok(std::fs::rename(&target, &copy)?);
        }
    }
    Err("수정본을 보관할 이름을 만들 수 없습니다".into())
}

fn remove_owned(folder: &Path, path: &str, written: &str) -> Result<()> {
    keep_edited(folder, path, written)?;
    let target = folder.join(path);
    match std::fs::remove_file(&target) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    // Notebook folders this left empty go too; a non-empty one refuses.
    let mut dir = target.parent();
    while let Some(d) = dir.filter(|d| *d != folder && d.starts_with(folder)) {
        if std::fs::remove_dir(d).is_err() {
            break;
        }
        dir = d.parent();
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Command {
    action: String,
}

/// `/api/mirror`: GET the status; POST `choose` (host folder picker), `sync` or `disable`.
pub(crate) fn settings(h: &Handler, r: &Request) -> Response {
    let Some(mirror) = h.mirror.as_ref() else {
        return Response::json(200, &json!({"ok": true, "data": {"available": false, "enabled": false, "folder": "", "last_sync": 0, "notes": 0, "error": ""}}));
    };
    if r.method == "GET" {
        return Response::json(200, &json!({"ok": true, "data": mirror.status()}));
    }
    if r.method != "POST" || !r.header("content-type").unwrap_or("").starts_with("application/json") {
        return Response::fail(415, "JSON required");
    }
    let Ok(command) = serde_json::from_slice::<Command>(&r.body) else {
        return Response::fail(400, "bad request");
    };
    let done = match command.action.as_str() {
        "choose" => mirror.choose().map(|chosen| json!({"cancelled": !chosen})),
        "sync" => {
            mirror.tick(true);
            Ok(json!({}))
        }
        "disable" => mirror.disable().map(|()| json!({})),
        _ => Err("unknown action".into()),
    };
    match done {
        Ok(result) => Response::json(200, &json!({"ok": true, "data": mirror.status(), "result": result})),
        Err(e) => Response::fail(400, e),
    }
}

#[cfg(test)]
mod tests;
