use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use url::Url;

#[path = "../src/__tests__/guidelines.rs"]
mod guidelines;

const PROTOCOL_TIMEOUT: Duration = Duration::from_secs(15);
static NEXT_WORKSPACE: AtomicU64 = AtomicU64::new(0);

struct TestServer {
    child: Child,
    input: ChildStdin,
    output: Receiver<Result<Value, String>>,
    reader: Option<JoinHandle<()>>,
    root: PathBuf,
    next_id: u64,
    capabilities: Value,
    initial_diagnostics: HashMap<String, Value>,
}

impl TestServer {
    fn start(files: &[(&str, &str)]) -> Self {
        let root = unique_temp_dir();
        for (name, text) in files {
            write_file(&root.join(name), text);
        }
        let config = m16t_core::load_workspace_config(&root).expect("valid fixture configuration");
        let mut initial_uris = m16t_core::discover_markdown(&root, &config)
            .into_iter()
            .map(|path| {
                Url::from_file_path(path)
                    .expect("initial file URI")
                    .to_string()
            })
            .collect::<HashSet<_>>();
        let binary = std::env::var_os("M16T_TEST_LSP_PATH")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_m16t-lsp").into());
        let mut child = Command::new(binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start m16t-lsp");
        let input = child.stdin.take().expect("server stdin");
        let mut output = BufReader::new(child.stdout.take().expect("server stdout"));
        let (sender, receiver) = mpsc::channel();
        let reader = thread::spawn(move || loop {
            let message = read_message(&mut output);
            let failed = message.is_err();
            if sender.send(message).is_err() || failed {
                break;
            }
        });
        let mut server = Self {
            child,
            input,
            output: receiver,
            reader: Some(reader),
            root,
            next_id: 1,
            capabilities: Value::Null,
            initial_diagnostics: HashMap::new(),
        };
        let root_uri = server.uri(&server.root);
        let initialized = server.call(
            "initialize",
            json!({
                "processId": null,
                "rootUri": root_uri,
                "capabilities": {
                    "general": { "positionEncodings": ["utf-8"] },
                    "workspace": { "didChangeWatchedFiles": { "dynamicRegistration": true } }
                },
                "workspaceFolders": null
            }),
        );
        assert!(initialized.get("error").is_none(), "{initialized}");
        server.capabilities = initialized["result"]["capabilities"].clone();
        server.notify("initialized", json!({}));
        server.wait_for(|message| {
            message["method"] == "window/logMessage"
                && message["params"]["message"] == "m16t language server initialized"
        });
        while !initial_uris.is_empty() {
            let message =
                server.wait_for(|message| message["method"] == "textDocument/publishDiagnostics");
            if let Some(uri) = message["params"]["uri"].as_str() {
                initial_uris.remove(uri);
                server
                    .initial_diagnostics
                    .insert(uri.to_owned(), message["params"].clone());
            }
        }
        server
    }

    fn uri(&self, path: &Path) -> String {
        Url::from_file_path(path).expect("file URI").to_string()
    }

    fn file_uri(&self, name: &str) -> String {
        self.uri(&self.root.join(name))
    }

    fn position_params(&self, name: &str, position: Value) -> Value {
        json!({ "textDocument": { "uri": self.file_uri(name) }, "position": position })
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let mut message = json!({ "jsonrpc": "2.0", "id": id, "method": method });
        if !params.is_null() {
            message["params"] = params;
        }
        self.write_message(message);
        self.wait_for(|message| message.get("id") == Some(&json!(id)))
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.write_message(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn write_message(&mut self, message: Value) {
        let payload = serde_json::to_vec(&message).expect("serialize JSON-RPC message");
        write!(self.input, "Content-Length: {}\r\n\r\n", payload.len())
            .expect("write JSON-RPC header");
        self.input.write_all(&payload).expect("write JSON-RPC body");
        self.input.flush().expect("flush JSON-RPC message");
    }

    fn wait_for<F>(&mut self, predicate: F) -> Value
    where
        F: Fn(&Value) -> bool,
    {
        let deadline = Instant::now() + PROTOCOL_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(!remaining.is_zero(), "timed out waiting for LSP message");
            let message = self
                .output
                .recv_timeout(remaining)
                .expect("LSP response deadline exceeded")
                .expect("valid LSP message");
            if message["method"] == "client/registerCapability" {
                let id = message.get("id").cloned().expect("registration request id");
                self.write_message(json!({ "jsonrpc": "2.0", "id": id, "result": null }));
            } else if predicate(&message) {
                return message;
            }
        }
    }

    fn diagnostics<F>(&mut self, name: &str, version: Option<i32>, predicate: F) -> Value
    where
        F: Fn(&Value) -> bool,
    {
        let uri = self.file_uri(name);
        self.wait_for(|message| {
            message["method"] == "textDocument/publishDiagnostics"
                && message["params"]["uri"] == uri
                && message["params"]["version"] == json!(version)
                && predicate(&message["params"]["diagnostics"])
        })["params"]["diagnostics"]
            .clone()
    }

    fn open(&mut self, name: &str, text: &str) -> Value {
        self.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": self.file_uri(name), "languageId": "markdown", "version": 1, "text": text
                }
            }),
        );
        self.diagnostics(name, Some(1), |_| true)
    }

    fn change(&mut self, name: &str, text: &str, version: i32) -> Value {
        self.notify(
            "textDocument/didChange",
            json!({
                "textDocument": { "uri": self.file_uri(name), "version": version },
                "contentChanges": [{ "text": text }]
            }),
        );
        self.diagnostics(name, Some(version), |_| true)
    }

    fn watch(&mut self, changes: &[(&str, u8)]) {
        let changes = changes
            .iter()
            .map(|(name, kind)| json!({ "uri": self.file_uri(name), "type": kind }))
            .collect::<Vec<_>>();
        self.notify(
            "workspace/didChangeWatchedFiles",
            json!({ "changes": changes }),
        );
    }

    fn shutdown(mut self) {
        let response = self.call("shutdown", Value::Null);
        assert!(response.get("error").is_none(), "{response}");
        self.write_message(json!({ "jsonrpc": "2.0", "method": "exit" }));
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn read_message(output: &mut BufReader<ChildStdout>) -> Result<Value, String> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        output
            .read_line(&mut line)
            .map_err(|error| error.to_string())?;
        if line.is_empty() {
            return Err("LSP exited before sending a message".into());
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length:") {
            content_length = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|error| error.to_string())?,
            );
        }
    }
    let length = content_length.ok_or("missing Content-Length header")?;
    if length > 16 * 1024 * 1024 {
        return Err("LSP response exceeds test harness limit".into());
    }
    let mut payload = vec![0; length];
    output
        .read_exact(&mut payload)
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&payload).map_err(|error| error.to_string())
}

fn unique_temp_dir() -> PathBuf {
    loop {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let serial = NEXT_WORKSPACE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "m16t-lsp-test-{}-{timestamp}-{serial}",
            std::process::id()
        ));
        match fs::create_dir(&root) {
            Ok(()) => return root,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create test workspace: {error}"),
        }
    }
}

fn write_file(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("document parent")).expect("create document directory");
    fs::write(path, text).expect("write test document");
}

fn document() -> &'static str {
    "---\nid: ORD-PRD-001\ntype: prd\ntitle: Test\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\n---\n\n# Requirement :rc:REQ-001\n"
}

fn typed_document(id: &str, status: &str, body: &str) -> String {
    format!("---\nid: {id}\ntype: prd\ntitle: Test\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: {status}\n---\n\n{body}")
}

fn position(text: &str, needle: &str) -> Value {
    let offset = text.find(needle).expect("authored token");
    let line = text[..offset].bytes().filter(|byte| *byte == b'\n').count();
    let start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    json!({ "line": line, "character": offset - start })
}

fn byte_offset(text: &str, position: &Value) -> usize {
    let line = position["line"].as_u64().expect("line") as usize;
    let character = position["character"].as_u64().expect("character") as usize;
    text.split_inclusive('\n')
        .take(line)
        .map(str::len)
        .sum::<usize>()
        + character
}

fn apply_edits(text: &str, edits: &Value, old_id: &str, new_id: &str) -> String {
    let mut edits = edits
        .as_array()
        .expect("workspace text edits")
        .iter()
        .map(|edit| {
            let start = byte_offset(text, &edit["range"]["start"]);
            let end = byte_offset(text, &edit["range"]["end"]);
            assert_eq!(
                &text[start..end],
                old_id,
                "rename must target only ID bytes"
            );
            assert_eq!(edit["newText"], new_id);
            (start, end)
        })
        .collect::<Vec<_>>();
    edits.sort_by_key(|edit| std::cmp::Reverse(edit.0));
    let mut result = text.to_owned();
    for (start, end) in edits {
        result.replace_range(start..end, new_id);
    }
    result
}

fn has_diagnostic_for(diagnostics: &Value, id: &str) -> bool {
    diagnostics
        .as_array()
        .expect("diagnostics array")
        .iter()
        .any(|diagnostic| {
            diagnostic["message"]
                .as_str()
                .unwrap_or_default()
                .contains(id)
        })
}

#[test]
fn publishes_diagnostics_for_incremental_changes() {
    let mut server = TestServer::start(&[("doc.md", document())]);
    assert_eq!(server.open("doc.md", document()), json!([]));
    let changed = format!("{}\nBroken reference: :rr:REQ-404\n", document());
    let diagnostics = server.change("doc.md", &changed, 2);
    assert!(diagnostics
        .as_array()
        .expect("diagnostics array")
        .iter()
        .any(|diagnostic| diagnostic["code"] == "unknown-reference"));
    server.shutdown();
}

/// Given a workspace containing a regular Markdown README
/// When the README is opened in the language server
/// Then no traceability metadata diagnostics are published for it
#[test]
fn ensure_lsp_ignores_plain_markdown() {
    // Arrange
    let text = "# README\n\nThis file does not need traceability metadata.\n";
    let mut server = TestServer::start(&[("README.md", text)]);
    // Act
    let diagnostics = server.open("README.md", text);
    // Assert
    assert_eq!(diagnostics, json!([]));
    server.shutdown();
}

#[test]
fn executes_graph_query_for_indexed_documents() {
    let second = "---\nid: ORD-PRD-002\ntype: prd\ntitle: Second\nversion: 1.0.0\nowner: team\nupdated_at: 2025-01-01\nstatus: draft\ndepends_on: [ORD-PRD-001]\n---\n";
    let mut server = TestServer::start(&[("one.md", document()), ("two.md", second)]);
    let response = server.call("workspace/executeCommand", json!({
        "command": "m16t.graphQuery",
        "arguments": [{ "target_id": "ORD-PRD-001/REQ-001", "depth": 1, "limit": 10, "direction": "upstream" }]
    }));
    assert!(response["result"]["nodes"]
        .as_array()
        .expect("graph nodes")
        .iter()
        .any(|node| node["id"] == "ORD-PRD-001/REQ-001"));
    server.shutdown();
}

/// Given ordinary/typed canonical pages and cross-file consumers
/// When navigation, references, hover, symbols, and graph requests are sent
/// Then they resolve the same terms at authored UTF-8 continuation positions
#[test]
fn ensure_terms_resolve_between_untyped_and_typed_files() {
    // Arrange
    let canonical = "## :td:example.tenant.member Tenant **member**\r\n\r\nA participant in a tenant.\r\n\r\n### Details\r\nNested explanation.\r\n\r\n## Other\r\nSibling must not appear in the definition.\r\n";
    let typed = typed_document(
        "ORD-PRD-003",
        "draft",
        "## :td:example.user.account User\n\nA global account.\n",
    );
    let consumer = typed_document(
        "ORD-PRD-002",
        "draft",
        "Résumé 🙂\r\ncontinuation é🙂 :tr:example.tenant.member.\r\n",
    );
    let guide = "# Guide\n\nUse :tr:example.tenant.member and :tr:example.user.account.\n";
    let mut server = TestServer::start(&[
        ("concepts.md", canonical),
        ("typed.md", &typed),
        ("consumer.md", &consumer),
        ("guide.md", guide),
    ]);
    for diagnostics in server.initial_diagnostics.values() {
        assert_eq!(diagnostics["diagnostics"], json!([]), "{diagnostics}");
    }
    assert_eq!(server.capabilities["positionEncoding"], "utf-8");
    // Act
    let token = position(&consumer, "example.tenant.member");
    let definition = server.call(
        "textDocument/definition",
        server.position_params("consumer.md", token.clone()),
    );
    let mut params = server.position_params("consumer.md", token.clone());
    params["context"] = json!({ "includeDeclaration": true });
    let references = server.call("textDocument/references", params);
    let hover = server.call(
        "textDocument/hover",
        server.position_params("consumer.md", token.clone()),
    );
    let typed_definition = server.call(
        "textDocument/definition",
        server.position_params("guide.md", position(guide, "example.user.account")),
    );
    let symbols = server.call("workspace/symbol", json!({ "query": "Tenant member" }));
    let graph = server.call("workspace/executeCommand", json!({ "command": "m16t.graphQuery", "arguments": [{ "target_id": "example.tenant.member", "depth": 1, "limit": 20, "direction": "upstream" }] }));
    // Assert
    assert_eq!(definition["result"]["uri"], server.file_uri("concepts.md"));
    assert_eq!(
        definition["result"]["range"]["start"],
        position(canonical, "example.tenant.member")
    );
    assert_eq!(
        typed_definition["result"]["uri"],
        server.file_uri("typed.md")
    );
    let references = references["result"]
        .as_array()
        .expect("term reference locations");
    assert_eq!(references.len(), 3);
    assert!(references.iter().any(
        |reference| reference["uri"] == server.file_uri("consumer.md")
            && reference["range"]["start"] == token
    ));
    assert_eq!(hover["result"]["range"]["start"], token);
    let markdown = hover["result"]["contents"]["value"]
        .as_str()
        .expect("hover Markdown");
    for expected in [
        "Tenant member",
        "example.tenant.member",
        "example.tenant",
        "concepts.md",
        "A participant",
        "Nested explanation",
    ] {
        assert!(markdown.contains(expected), "{markdown}");
    }
    assert!(!markdown.contains("Sibling must not appear"));
    assert!(symbols["result"]
        .as_array()
        .expect("term symbols")
        .iter()
        .any(|symbol| symbol["name"]
            .as_str()
            .unwrap_or_default()
            .contains("example.tenant.member")
            && symbol["location"]["uri"] == server.file_uri("concepts.md")));
    let nodes = graph["result"]["nodes"]
        .as_array()
        .expect("term graph nodes");
    assert!(nodes
        .iter()
        .any(|node| node["id"] == "example.tenant.member"));
    assert!(nodes.iter().any(|node| node["id"] == "source:guide.md"));
    assert!(!nodes.iter().any(|node| node["id"]
        .as_str()
        .unwrap_or_default()
        .starts_with("source:/")));
    server.shutdown();
}

/// Given a long definition and an unsaved ordinary completion buffer
/// When hover and colon/dot-triggered completion requests are sent
/// Then hover is bounded, ID prefixes complete, and protected examples stay inert
#[test]
fn ensure_term_hover_is_bounded_and_namespace_completion_is_core_filtered() {
    // Arrange
    let long_definition = format!(
        "## :td:example.tenant.member Tenant member\n\n{}\n",
        "A member participates. ".repeat(400)
    );
    let user = "## :td:example.user.account User\n\nA global account.\n";
    let mut server = TestServer::start(&[("member.md", &long_definition), ("user.md", user)]);
    let triggers = server.capabilities["completionProvider"]["triggerCharacters"]
        .as_array()
        .expect("completion triggers");
    assert!(triggers.contains(&json!(":")) && triggers.contains(&json!(".")));
    server.open("scratch.md", ":tr:");
    // Act
    let mut params = server.position_params("scratch.md", json!({ "line": 0, "character": 4 }));
    params["context"] = json!({ "triggerKind": 2, "triggerCharacter": ":" });
    let all = server.call("textDocument/completion", params);
    let prefix = ":tr:example.tenant.";
    let at = |text: &str| json!({ "line": 0, "character": text.len() });
    server.change("scratch.md", prefix, 2);
    let mut params = server.position_params("scratch.md", at(prefix));
    params["context"] = json!({ "triggerKind": 2, "triggerCharacter": "." });
    let namespace = server.call("textDocument/completion", params);
    let hover = server.call(
        "textDocument/hover",
        server.position_params(
            "member.md",
            position(&long_definition, "example.tenant.member"),
        ),
    );
    server.change("scratch.md", "`:tr:example.tenant.`", 3);
    let protected = server.call(
        "textDocument/completion",
        server.position_params("scratch.md", at("`:tr:example.tenant.")),
    );
    let term_prefix = ":tr:example.tenant.me";
    server.change("scratch.md", &format!("{term_prefix}."), 4);
    let punctuation = server.call(
        "textDocument/completion",
        server.position_params("scratch.md", at(term_prefix)),
    );
    // Assert
    let all = all["result"].as_array().expect("term completion items");
    assert_eq!(all.len(), 2);
    assert!(all
        .iter()
        .any(|item| item["label"] == "example.user.account"));
    let items = namespace["result"]
        .as_array()
        .expect("namespace completion items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["label"], "example.tenant.member");
    assert_eq!(items[0]["textEdit"]["newText"], "example.tenant.member");
    assert_eq!(
        items[0]["textEdit"]["range"]["start"],
        json!({ "line": 0, "character": 4 })
    );
    assert_eq!(items[0]["textEdit"]["range"]["end"], at(prefix));
    let markdown = hover["result"]["contents"]["value"]
        .as_str()
        .expect("bounded hover");
    assert!(markdown.chars().count() < 4096 && markdown.contains("Definition truncated"));
    assert!(protected["result"].is_null() || protected["result"] == json!([]));
    assert_eq!(
        punctuation["result"][0]["textEdit"]["range"]["end"],
        at(term_prefix)
    );
    server.shutdown();
}

/// Given unsaved UTF-8/CRLF tokens, protected examples, and inactive occurrences
/// When byte-ranged changes and valid/invalid/colliding global renames are requested
/// Then all live tokens change, including inactive usages, but no protected/title/prefix bytes change
#[test]
fn ensure_term_rename_updates_unsaved_utf8_tokens_without_touching_protected_text() {
    // Arrange
    let id = "example.tenant.member";
    let new_id = "example.tenant.participant";
    let disk = "## :td:example.tenant.member Tenant member\n\nA member.\n";
    let canonical = "## :td:example.tenant.member Human **display** title\r\n\r\nUnsaved canonical definition.\r\n";
    let archived = typed_document("ORD-PRD-004", "superseded", "## :td:example.tenant.owner Owner\n\nAn archived owner mentions :tr:example.tenant.member.\nMalformed :tr:example.tenant.member.extra.\n");
    let text = "é🙂 :tr:example.tenant.member.\r\ncontinuation\r\n  :tr:example.tenant.member.\r\n\r\n`:tr:example.tenant.member`\r\n\r\n```md\r\n:tr:example.tenant.member\r\n```\r\n\r\n    :tr:example.tenant.member\r\n\r\n> :tr:example.tenant.member\r\n\r\n<!-- :tr:example.tenant.member -->\r\n\r\n<span>:tr:example.tenant.member</span>\r\n\r\n[link :tr:example.tenant.member](else.md)\r\n";
    let mut server = TestServer::start(&[
        ("concept.md", disk),
        ("usage.md", "# Disk version\n"),
        ("archived.md", &archived),
    ]);
    assert_eq!(server.open("concept.md", canonical), json!([]));
    assert_eq!(server.open("usage.md", text), json!([]));
    // Act: replace the four-byte emoji using advertised byte offsets.
    server.notify("textDocument/didChange", json!({ "textDocument": { "uri": server.file_uri("usage.md"), "version": 2 }, "contentChanges": [{ "range": { "start": { "line": 0, "character": 2 }, "end": { "line": 0, "character": 6 } }, "text": "界" }] }));
    assert_eq!(server.diagnostics("usage.md", Some(2), |_| true), json!([]));
    let changed = text.replacen("🙂", "界", 1);
    let token = position(&changed, id);
    let mut params = server.position_params("usage.md", token.clone());
    params["newName"] = json!("Example.tenant.member");
    let invalid = server.call("textDocument/rename", params);
    let mut params = server.position_params("usage.md", token.clone());
    params["newName"] = json!("example.tenant.owner");
    let collision = server.call("textDocument/rename", params);
    let mut params = server.position_params("usage.md", token.clone());
    params["newName"] = json!(new_id);
    let rename = server.call("textDocument/rename", params);
    let mut params = server.position_params("usage.md", token.clone());
    params["context"] = json!({ "includeDeclaration": false });
    let references = server.call("textDocument/references", params);
    // Assert
    assert_eq!(invalid["error"]["code"], -32602);
    assert_eq!(collision["error"]["code"], -32602);
    assert!(invalid.get("result").is_none() && collision.get("result").is_none());
    let changes = rename["result"]["changes"]
        .as_object()
        .expect("global term workspace edit");
    assert_eq!(changes.len(), 3);
    let canonical_edits = &changes[&server.file_uri("concept.md")];
    let usage_edits = &changes[&server.file_uri("usage.md")];
    let archived_edits = &changes[&server.file_uri("archived.md")];
    assert_eq!(
        canonical_edits.as_array().expect("declaration edit").len(),
        1
    );
    assert_eq!(usage_edits.as_array().expect("live usage edits").len(), 2);
    assert_eq!(
        archived_edits
            .as_array()
            .expect("inactive usage edit")
            .len(),
        1
    );
    assert_eq!(usage_edits[0]["range"]["start"], token);
    assert_eq!(
        apply_edits(canonical, canonical_edits, id, new_id),
        canonical.replacen(id, new_id, 1)
    );
    assert_eq!(
        apply_edits(&changed, usage_edits, id, new_id),
        changed.replacen(id, new_id, 2)
    );
    assert_eq!(
        apply_edits(&archived, archived_edits, id, new_id),
        archived.replacen(id, new_id, 1)
    );
    let references = references["result"]
        .as_array()
        .expect("active reference locations");
    assert_eq!(references.len(), 2);
    assert!(references
        .iter()
        .any(|reference| reference["range"]["start"] == token));
    assert!(references
        .iter()
        .any(|reference| reference["range"]["start"]["line"] == 2));
    server.shutdown();
}

/// Given configured includes/excludes and an excluded canonical source
/// When excluded/out-of-bound files are opened, changed, or watched
/// Then only local syntax diagnostics apply and those buffers never donate terms
#[test]
fn ensure_discovery_boundaries_apply_to_initial_open_change_and_watch() {
    // Arrange
    let config = "[workspace]\nincludes = [\"docs\"]\nexcludes = [\"docs/excluded\"]\n";
    let canonical = "## :td:example.tenant.member Tenant member\n\nA member.\n";
    let excluded = "## :td:example.secret.hidden Secret\n\nA hidden term.\n";
    let consumer = "Use :tr:example.tenant.member and :tr:example.secret.hidden.\n";
    let mut server = TestServer::start(&[
        ("m16t.toml", config),
        ("docs/canonical.MD", canonical),
        ("docs/excluded/hidden.md", excluded),
        ("docs/consumer.md", consumer),
    ]);
    let initial = &server.initial_diagnostics[&server.file_uri("docs/consumer.md")]["diagnostics"];
    assert!(has_diagnostic_for(initial, "example.secret.hidden"));
    assert!(!has_diagnostic_for(initial, "example.tenant.member"));
    // Act
    let malformed = format!("{excluded}\n## :td:INVALID Bad ID\n\nBad spelling.\n");
    let local = server.open("docs/excluded/hidden.md", &malformed);
    assert!(!local
        .as_array()
        .expect("local syntax diagnostics")
        .is_empty());
    server.change("docs/excluded/hidden.md", excluded, 2);
    assert_eq!(server.open("outside.MD", excluded), json!([]));
    write_file(&server.root.join("docs/excluded/watched.MD"), excluded);
    write_file(&server.root.join("outside-watched.md"), excluded);
    server.watch(&[("docs/excluded/watched.MD", 1), ("outside-watched.md", 1)]);
    server.diagnostics("docs/consumer.md", None, |diagnostics| {
        has_diagnostic_for(diagnostics, "example.secret.hidden")
    });
    let symbols = server.call(
        "workspace/symbol",
        json!({ "query": "example.secret.hidden" }),
    );
    let missing = server.call(
        "textDocument/definition",
        server.position_params(
            "docs/consumer.md",
            position(consumer, "example.secret.hidden"),
        ),
    );
    let found = server.call(
        "textDocument/definition",
        server.position_params(
            "docs/consumer.md",
            position(consumer, "example.tenant.member"),
        ),
    );
    // Assert
    assert_eq!(symbols["result"], json!([]));
    assert!(missing["result"].is_null());
    assert_eq!(found["result"]["uri"], server.file_uri("docs/canonical.MD"));
    server.shutdown();
}

/// Given canonical and consumer buffers which differ from disk
/// When watcher and both configuration-refresh notifications run
/// Then unsaved content survives, exclusion removes donors, and reinclusion restores resolution
#[test]
fn ensure_configuration_and_watcher_refresh_preserve_unsaved_buffers() {
    // Arrange
    let included = "[workspace]\nincludes = [\"docs\"]\nexcludes = []\n";
    let excluded = "[workspace]\nincludes = [\"docs\"]\nexcludes = [\"docs/canonical.MD\"]\n";
    let disk = "## :td:example.tenant.member Disk term\n\nDisk definition.\n";
    let unsaved = "## :td:example.tenant.unsaved Unsaved term\n\nUnsaved definition.\n";
    let usage = "Unsaved reference :tr:example.tenant.unsaved.\n";
    let mut server = TestServer::start(&[
        ("m16t.toml", included),
        ("docs/canonical.MD", disk),
        ("docs/consumer.md", "Disk consumer.\n"),
    ]);
    server.open("docs/canonical.MD", unsaved);
    assert_eq!(server.open("docs/consumer.md", usage), json!([]));
    // Act
    server.watch(&[("docs/canonical.MD", 2)]);
    assert_eq!(
        server.diagnostics("docs/consumer.md", Some(1), |_| true),
        json!([])
    );
    let before = server.call(
        "textDocument/definition",
        server.position_params(
            "docs/consumer.md",
            position(usage, "example.tenant.unsaved"),
        ),
    );
    write_file(&server.root.join("m16t.toml"), excluded);
    server.watch(&[("m16t.toml", 2)]);
    let excluded_diagnostics = server.diagnostics("docs/consumer.md", Some(1), |diagnostics| {
        has_diagnostic_for(diagnostics, "example.tenant.unsaved")
    });
    let excluded_symbols = server.call(
        "workspace/symbol",
        json!({ "query": "example.tenant.unsaved" }),
    );
    write_file(&server.root.join("m16t.toml"), included);
    server.notify(
        "workspace/didChangeConfiguration",
        json!({ "settings": {} }),
    );
    let restored = server.diagnostics("docs/consumer.md", Some(1), |diagnostics| {
        diagnostics == &json!([])
    });
    let after = server.call(
        "textDocument/hover",
        server.position_params(
            "docs/consumer.md",
            position(usage, "example.tenant.unsaved"),
        ),
    );
    server.notify(
        "textDocument/didClose",
        json!({ "textDocument": { "uri": server.file_uri("docs/canonical.MD") } }),
    );
    let closed = server.diagnostics("docs/consumer.md", Some(1), |diagnostics| {
        has_diagnostic_for(diagnostics, "example.tenant.unsaved")
    });
    // Assert
    assert_eq!(
        before["result"]["uri"],
        server.file_uri("docs/canonical.MD")
    );
    assert!(has_diagnostic_for(
        &excluded_diagnostics,
        "example.tenant.unsaved"
    ));
    assert_eq!(excluded_symbols["result"], json!([]));
    assert_eq!(restored, json!([]));
    assert!(after["result"]["contents"]["value"]
        .as_str()
        .expect("unsaved hover")
        .contains("Unsaved definition."));
    assert!(has_diagnostic_for(&closed, "example.tenant.unsaved"));
    server.shutdown();
}

/// Given a canonical file with diagnostics and a cross-file consumer
/// When it is moved and deleted through watched-file events
/// Then navigation follows the move, deletion unresolves references, and stale diagnostics clear
#[test]
fn ensure_moves_and_deletions_refresh_resolution_and_clear_stale_diagnostics() {
    // Arrange
    let canonical =
        "## :td:example.tenant.member Tenant member\n\nA member mentions :tr:example.tenant.missing.\n";
    let consumer = "Use :tr:example.tenant.member.\n";
    let mut server = TestServer::start(&[("a.md", canonical), ("consumer.md", consumer)]);
    assert!(has_diagnostic_for(
        &server.initial_diagnostics[&server.file_uri("a.md")]["diagnostics"],
        "example.tenant.missing"
    ));
    // Act
    fs::rename(server.root.join("a.md"), server.root.join("b.MD")).expect("move canonical file");
    server.watch(&[("a.md", 3), ("b.MD", 1)]);
    let old = server.diagnostics("a.md", None, |diagnostics| diagnostics == &json!([]));
    server.diagnostics("b.MD", None, |diagnostics| {
        has_diagnostic_for(diagnostics, "example.tenant.missing")
    });
    let moved = server.call(
        "textDocument/definition",
        server.position_params("consumer.md", position(consumer, "example.tenant.member")),
    );
    fs::remove_file(server.root.join("b.MD")).expect("delete canonical file");
    server.watch(&[("b.MD", 3)]);
    let deleted = server.diagnostics("b.MD", None, |diagnostics| diagnostics == &json!([]));
    let diagnostics = server.diagnostics("consumer.md", None, |diagnostics| {
        has_diagnostic_for(diagnostics, "example.tenant.member")
    });
    let missing = server.call(
        "textDocument/definition",
        server.position_params("consumer.md", position(consumer, "example.tenant.member")),
    );
    // Assert
    assert_eq!(old, json!([]));
    assert_eq!(moved["result"]["uri"], server.file_uri("b.MD"));
    assert_eq!(deleted, json!([]));
    assert!(has_diagnostic_for(&diagnostics, "example.tenant.member"));
    assert!(missing["result"].is_null());
    server.shutdown();
}

/// Given duplicate declarations, inactive vocabulary, and an extended malformed target
/// When diagnostics and navigation are requested over the actual protocol
/// Then no ambiguous/inactive/prefix target resolves and every duplicate location is diagnosed
#[test]
fn ensure_term_diagnostics_reject_duplicates_inactive_targets_and_partial_ids() {
    // Arrange
    let canonical = "## :td:example.tenant.member Tenant member\n\nAn active definition.\n";
    let archived = typed_document("ORD-PRD-005", "superseded", "## :td:example.tenant.member Archived member\n\nA duplicate archived definition.\n\n## :td:example.tenant.archived Archived term\n\nAn inactive unique term.\n");
    let same_file = "## :td:example.tenant.same Same\n\nFirst definition.\n\n## :td:example.tenant.same Same\n\nSecond definition.\n";
    let valid = "## :td:example.user.account User\n\nA global account.\n";
    let consumer = typed_document("ORD-PRD-006", "draft", "Use :tr:example.tenant.member and :tr:example.tenant.archived.\nMalformed :tr:example.user.account.extra; valid :tr:example.user.account.\n");
    let mut server = TestServer::start(&[
        ("canonical.md", canonical),
        ("archived.md", &archived),
        ("same.md", same_file),
        ("valid.md", valid),
        ("consumer.md", &consumer),
    ]);
    // Act
    let ambiguous = server.call(
        "textDocument/definition",
        server.position_params("consumer.md", position(&consumer, "example.tenant.member")),
    );
    let inactive = server.call(
        "textDocument/definition",
        server.position_params(
            "consumer.md",
            position(&consumer, "example.tenant.archived"),
        ),
    );
    let partial = server.call(
        "textDocument/definition",
        server.position_params(
            "consumer.md",
            position(&consumer, "example.user.account.extra"),
        ),
    );
    let symbols = server.call("workspace/symbol", json!({ "query": "example.tenant" }));
    let mut params = server.position_params("valid.md", position(valid, "example.user.account"));
    params["context"] = json!({ "includeDeclaration": false });
    let references = server.call("textDocument/references", params);
    let mut params = server.position_params("valid.md", position(valid, "example.user.account"));
    params["newName"] = json!("example.user.account.extra");
    let invalid_rename = server.call("textDocument/rename", params);
    // Assert
    for name in ["canonical.md", "archived.md"] {
        assert!(has_diagnostic_for(
            &server.initial_diagnostics[&server.file_uri(name)]["diagnostics"],
            "example.tenant.member"
        ));
    }
    let duplicate_locations = server.initial_diagnostics[&server.file_uri("same.md")]
        ["diagnostics"]
        .as_array()
        .expect("same-file duplicate diagnostics")
        .iter()
        .filter(|diagnostic| {
            diagnostic["message"]
                .as_str()
                .unwrap_or_default()
                .contains("example.tenant.same")
        })
        .collect::<Vec<_>>();
    assert!(duplicate_locations.len() >= 2);
    let consumer_diagnostics =
        &server.initial_diagnostics[&server.file_uri("consumer.md")]["diagnostics"];
    for target in [
        "example.tenant.member",
        "example.tenant.archived",
        "example.user.account.extra",
    ] {
        assert!(
            has_diagnostic_for(consumer_diagnostics, target),
            "{consumer_diagnostics}"
        );
    }
    assert!(ambiguous["result"].is_null());
    assert!(inactive["result"].is_null());
    assert!(partial["result"].is_null());
    assert_eq!(symbols["result"], json!([]));
    assert_eq!(
        references["result"]
            .as_array()
            .expect("only complete valid references")
            .len(),
        1
    );
    assert_eq!(invalid_rename["error"]["code"], -32602);
    server.shutdown();
}
