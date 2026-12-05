use super::*;
use crate::engine::fake::request;
use crate::Deadline;

/// The real engine in-process.
struct Real(Mutex<inkism_engine::Engine>);
impl Engine for Real {
    fn call(&self, _: Deadline, request: &[u8]) -> Result<Vec<u8>> {
        let req: Value = serde_json::from_slice(request)?;
        Ok(serde_json::to_vec(&self.0.lock().unwrap().execute(req))?)
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    folder: PathBuf,
    engine: Arc<Real>,
    mirror: Arc<Mirror>,
    handler: Handler,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let engine = Arc::new(Real(Mutex::new(inkism_engine::Engine::open(dir.path().join("notes.db").to_str().unwrap()).unwrap())));
    let folder = dir.path().join("mirror");
    std::fs::create_dir(&folder).unwrap();
    let picked = folder.clone();
    let picker: FolderPicker = Box::new(move || Ok(Some(picked.clone())));
    let mirror = Mirror::with_path(engine.clone(), None, Some(picker), Some(dir.path().join("notes.db.mirror.json")));
    let handler = Handler { mirror: Some(mirror.clone()), ..Handler::default() };
    Fixture { _dir: dir, folder, engine, mirror, handler }
}

impl Fixture {
    fn rpc(&self, req: Value) -> Value {
        let reply = self.engine.0.lock().unwrap().execute(req);
        assert_eq!(reply["ok"], true, "{reply}");
        reply["data"].clone()
    }
    fn note(&self, title: &str, content: &str, format: &str, extra: Value) -> String {
        let mut note = json!({"title": title, "content": content, "content_format": format});
        note.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let id = self.rpc(json!({"op": "save", "note": note}))["id"].as_str().unwrap().to_string();
        std::thread::sleep(std::time::Duration::from_millis(2)); // distinct updated_at
        id
    }
    fn command(&self, action: &str) -> Value {
        let out = self.handler.handle(&request("POST", "x", "/api/mirror", &json!({"action": action}).to_string(), &[("Content-Type", "application/json")]));
        let v: Value = serde_json::from_slice(&out.body).unwrap();
        assert_eq!(out.status, 200, "{v}");
        assert_eq!(v["data"]["error"], "", "{v}");
        v
    }
    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.folder.join(path)).unwrap_or_else(|e| panic!("{path}: {e}; have {:?}", self.files()))
    }
    fn files(&self) -> Vec<String> {
        fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else {
                    out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.folder, &self.folder, &mut out);
        out.retain(|f| f != MANIFEST && f != README);
        out.sort();
        out
    }
}

#[test]
fn notes_become_markdown_files_in_notebook_folders() {
    let f = fixture();
    let work = f.rpc(json!({"op": "save_notebook", "name": "업무"}))["id"].as_str().unwrap().to_string();
    let sub = f.rpc(json!({"op": "save_notebook", "name": "회의: 주간", "parent_id": work}))["id"].as_str().unwrap().to_string();
    f.note("계획", "# 계획\n\n- [ ] 할 일\n", "markdown", json!({"tags": ["a", "b"]}));
    f.note("주간 회의?", "<h2>안건</h2><p>첫째 <strong>굵게</strong></p>", "html", json!({"notebook_id": sub}));
    let v = f.command("choose");
    assert_eq!(v["data"]["enabled"], true);
    assert_eq!(v["data"]["notes"], 2);
    assert_eq!(f.files(), ["계획.md", "업무/회의 주간/주간 회의.md"]);
    let plan = f.read("계획.md");
    assert!(plan.starts_with("---\nid: \""), "{plan}");
    assert!(plan.contains("\ntitle: \"계획\"\ntags: [\"a\",\"b\"]\n"), "{plan}");
    assert!(plan.ends_with("---\n\n# 계획\n\n- [ ] 할 일\n"), "{plan}");
    let meeting = f.read("업무/회의 주간/주간 회의.md");
    assert!(meeting.contains("\nnotebook: \"업무/회의 주간\"\n"), "{meeting}");
    assert!(meeting.ends_with("---\n\n## 안건\n\n첫째 **굵게**\n"), "{meeting}");
}

#[test]
fn rich_task_lists_and_tables_stay_readable() {
    let html = r#"<ul data-type="taskList"><li data-checked="true" data-type="taskItem"><label><input type="checkbox" checked="checked"><span></span></label><div><p>끝낸 일</p></div></li><li data-checked="false" data-type="taskItem"><label><input type="checkbox"><span></span></label><div><p>남은 일</p></div></li></ul><p id="ink-block-1">문단</p><table><tbody><tr><th><p>이름</p></th><th><p>값</p></th></tr><tr><td><p>가</p></td><td><p>1</p></td></tr></tbody></table>"#;
    let markdown = html_to_markdown(html).unwrap();
    assert!(markdown.contains("[x] 끝낸 일"), "{markdown}");
    assert!(markdown.contains("[ ] 남은 일"), "{markdown}");
    assert!(markdown.contains("문단"), "{markdown}");
    assert!(markdown.contains("| 이름 | 값 |"), "{markdown}");
    assert!(!markdown.contains("INKISMTASK") && !markdown.contains("<label"), "{markdown}");
}

#[test]
fn edits_renames_and_trash_follow_the_library() {
    let f = fixture();
    let a = f.note("하나", "첫 내용", "markdown", json!({}));
    let b = f.note("둘", &format!("[하나](note://{a}) 참고"), "markdown", json!({}));
    f.command("choose");
    assert_eq!(f.read("둘.md").lines().last().unwrap(), "[하나](하나.md) 참고");

    // An edit rewrites the file.
    let current = f.rpc(json!({"op": "get", "id": a}));
    f.rpc(json!({"op": "save", "note": {"id": a, "title": "하나", "content": "바뀐 내용", "content_format": "markdown", "revision": current["revision"]}}));
    f.command("sync");
    assert!(f.read("하나.md").ends_with("바뀐 내용\n"));

    // A rename moves the file and rewrites the note that links to it.
    let current = f.rpc(json!({"op": "get", "id": a}));
    f.rpc(json!({"op": "patch", "id": a, "revision": current["revision"], "changes": {"title": "하나 (새 이름)"}}));
    f.command("sync");
    assert_eq!(f.files(), ["둘.md", "하나 (새 이름).md"]);
    assert_eq!(f.read("둘.md").lines().last().unwrap(), "[하나](하나%20%28새%20이름%29.md) 참고");

    // Trash removes it; the link falls back to the app scheme.
    f.rpc(json!({"op": "patch", "id": a, "changes": {"trashed": true}}));
    f.command("sync");
    assert_eq!(f.files(), ["둘.md"]);
    assert_eq!(f.read("둘.md").lines().last().unwrap(), format!("[하나](inkism://note/{a}) 참고"));
    let _ = b;
}

#[test]
fn same_titles_get_distinct_files() {
    let f = fixture();
    let a = f.note("메모", "a", "markdown", json!({}));
    let b = f.note("메모", "b", "markdown", json!({}));
    f.note("CON", "c", "markdown", json!({}));
    f.note("", "d", "markdown", json!({}));
    f.command("choose");
    let mut expected = vec!["_CON.md".to_string(), format!("메모 ({}).md", &a[..8]), format!("메모 ({}).md", &b[..8]), "제목 없음.md".to_string()];
    expected.sort();
    assert_eq!(f.files(), expected);
}

#[test]
fn a_file_edited_in_the_folder_is_kept_before_it_is_replaced() {
    let f = fixture();
    let a = f.note("노트", "원래", "markdown", json!({}));
    f.command("choose");
    std::fs::write(f.folder.join("노트.md"), "밖에서 고침").unwrap();
    let current = f.rpc(json!({"op": "get", "id": a}));
    f.rpc(json!({"op": "save", "note": {"id": a, "title": "노트", "content": "앱에서 고침", "content_format": "markdown", "revision": current["revision"]}}));
    f.command("sync");
    let files = f.files();
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(f.read("노트.md").ends_with("앱에서 고침\n"));
    let kept = files.iter().find(|p| p.starts_with("노트 (수정본 ")).unwrap();
    assert_eq!(f.read(kept), "밖에서 고침");
}

#[test]
fn a_folder_with_other_files_is_refused_and_unknown_files_survive() {
    let f = fixture();
    std::fs::write(f.folder.join("내 문서.txt"), "남의 파일").unwrap();
    let out = f.handler.handle(&request("POST", "x", "/api/mirror", r#"{"action":"choose"}"#, &[("Content-Type", "application/json")]));
    assert_eq!(out.status, 400);
    assert_eq!(f.mirror.status()["enabled"], false);
    assert_eq!(f.files(), ["내 문서.txt"]);

    // Once it is a mirror folder, files the mirror did not write are left alone.
    std::fs::remove_file(f.folder.join("내 문서.txt")).unwrap();
    let a = f.note("노트", "x", "markdown", json!({}));
    f.command("choose");
    std::fs::write(f.folder.join("따로 둔 파일.md"), "사용자 파일").unwrap();
    f.rpc(json!({"op": "patch", "id": a, "changes": {"trashed": true}}));
    f.command("sync");
    assert_eq!(f.files(), ["따로 둔 파일.md"]);
}

#[test]
fn disabled_mirror_writes_nothing_and_settings_survive_restart() {
    let f = fixture();
    f.note("노트", "x", "markdown", json!({}));
    f.command("choose");
    f.command("disable");
    f.note("나중", "y", "markdown", json!({}));
    f.mirror.tick(true);
    assert_eq!(f.files(), ["노트.md"]);
    let again = Mirror::with_path(f.engine.clone(), None, None, f.mirror.path.clone());
    assert_eq!(again.status()["enabled"], false);
    assert_eq!(again.status()["folder"], f.folder.to_string_lossy().as_ref());
    assert_eq!(again.status()["available"], false);
}

#[test]
fn unchanged_library_skips_the_pass() {
    let f = fixture();
    f.note("노트", "x", "markdown", json!({}));
    f.command("choose");
    let before = f.mirror.status()["last_sync"].clone();
    std::thread::sleep(std::time::Duration::from_millis(5));
    f.mirror.tick(false);
    assert_eq!(f.mirror.status()["last_sync"], before);
    f.note("둘", "y", "markdown", json!({}));
    f.mirror.tick(false);
    assert_eq!(f.files(), ["노트.md", "둘.md"]);
}

#[test]
fn a_failed_pass_does_not_turn_its_own_files_into_edits() {
    let f = fixture();
    f.note("먼저", "본문", "markdown", json!({}));
    // This fixture has no attachment store, so exporting the picture fails the pass.
    let broken = f.note("그림", "![x](/api/attachments/11111111-1111-4111-8111-111111111111)", "markdown", json!({}));
    f.handler.handle(&request("POST", "x", "/api/mirror", &json!({"action": "choose"}).to_string(), &[("Content-Type", "application/json")]));
    assert_ne!(f.mirror.status()["error"], "");
    assert!(f.files().contains(&"먼저.md".to_string()), "{:?}", f.files());
    f.mirror.tick(true);
    f.rpc(json!({"op": "patch", "id": broken, "changes": {"trashed": true}}));
    f.command("sync");
    assert_eq!(f.files(), ["먼저.md"]);
}

#[test]
fn a_path_taken_over_by_another_note_is_not_kept_as_an_edit() {
    let f = fixture();
    let a = f.note("가", "a", "markdown", json!({}));
    let b = f.note("나", "b", "markdown", json!({}));
    f.command("choose");
    for (id, title) in [(&a, "나"), (&b, "가")] {
        let current = f.rpc(json!({"op": "get", "id": id}));
        f.rpc(json!({"op": "patch", "id": id, "revision": current["revision"], "changes": {"title": title}}));
    }
    f.command("sync");
    assert_eq!(f.files(), ["가.md", "나.md"]);
    assert!(f.read("가.md").ends_with("b
"));
    assert!(f.read("나.md").ends_with("a
"));
}

#[test]
fn path_helpers() {
    assert_eq!(segment("a/b:c*?  d. ", "x"), "a b c d");
    assert_eq!(segment("...", "x"), "x");
    assert_eq!(segment(".hidden", "x"), "_.hidden");
    assert_eq!(segment("com1.txt", "x"), "_com1.txt");
    assert_eq!(segment(&"가".repeat(200), "x").chars().count(), MAX_NAME);
    assert_eq!(relative("", "a.md"), "a.md");
    assert_eq!(relative("x/y", "x/z/a b.md"), "../z/a%20b.md");
    assert_eq!(relative("x/y", "_attachments/id.png"), "../../_attachments/id.png");
    assert_eq!(relative("x", "x/a.md"), "a.md");
}
