//! A Yoto API that keeps the cards and audio it is sent.
//!
//! Routes and response shapes are the ones the client and `tests/cli.rs`
//! use; the card fields follow yoto.dev's reference pages for `GET` and
//! `POST /content`. Not verified against Yoto, and assumed here:
//! - `POST /content` with a `cardId` stores the body as the whole card, so a
//!   field left out is lost. The reference does not say what happens to
//!   omitted fields.
//! - Yoto keeps `userId` and `updatedAt` itself and keeps the `createdAt`
//!   it is sent.
//! - Card contents are stored as sent; the service's own derivations (such as
//!   `author` from `authors`) are not reproduced.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use mockito::{Matcher, Mock, Request, Server, ServerGuard};
use serde_json::{Value, json};

pub const OWNER: &str = "auth0|owner";
pub const SERVER_TIME: &str = "2030-01-01T00:00:00.000Z";

#[derive(Default)]
pub struct State {
    /// In the order `GET /content/mine` lists them.
    pub cards: Vec<Value>,
    /// Uploaded audio: the source file's SHA-256 and its length.
    audio: BTreeMap<String, usize>,
    created: usize,
    /// A title given to a card elsewhere while audio is being uploaded.
    pub rename_during_upload: Option<(String, String)>,
    /// A description given to a card elsewhere while audio is being uploaded.
    pub describe_during_upload: Option<(String, String)>,
    /// How many more cards can be read before reading one is refused.
    pub reads_allowed: Option<usize>,
    covers: usize,
    unknown: Vec<String>,
}

pub struct Twin {
    server: ServerGuard,
    state: Arc<Mutex<State>>,
    _mocks: Vec<Mock>,
    pub tmp: tempfile::TempDir,
}

thread_local! {
    /// mockito asks for the status and then the body of a request on one
    /// thread; the request is handled once, when the status is asked for.
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

impl Twin {
    pub fn start() -> Twin {
        let mut server = Server::new();
        let state = Arc::new(Mutex::new(State::default()));
        let base = server.url();
        let mocks = ["GET", "POST", "PUT", "DELETE", "PATCH"]
            .into_iter()
            .map(|method| {
                let (state, base) = (state.clone(), base.clone());
                server
                    .mock(method, Matcher::Any)
                    .with_status_code_from_request(move |req| {
                        let (status, body) = handle(&mut state.lock().unwrap(), &base, req);
                        REPLY.set(body.to_string().into_bytes());
                        status
                    })
                    .with_body_from_request(|_| REPLY.take())
                    .create()
            })
            .collect();
        let tmp = tempfile::tempdir().unwrap();
        let expires_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 3600;
        std::fs::write(
            tmp.path().join("tokens.json"),
            json!({"client_id": "client-1", "access_token": "tok", "expires_at": expires_at})
                .to_string(),
        )
        .unwrap();
        Twin {
            server,
            state,
            _mocks: mocks,
            tmp,
        }
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// How many audio files have been uploaded.
    pub fn uploaded_audio(&self) -> usize {
        self.state().audio.len()
    }

    pub fn seed(&self, card: Value) {
        self.state().cards.push(card);
    }

    pub fn card(&self, id: &str) -> Value {
        self.state()
            .cards
            .iter()
            .find(|c| c["cardId"] == id)
            .unwrap_or_else(|| panic!("no card {id}"))
            .clone()
    }

    fn run(&self, args: &[&str]) -> (i32, String, String) {
        self.run_as("json", args)
    }

    fn run_as(&self, output: &str, args: &[&str]) -> (i32, String, String) {
        let url = self.server.url();
        let out = Command::new(env!("CARGO_BIN_EXE_yoto-cli"))
            .args(args)
            .args(["-o", output])
            .current_dir(self.tmp.path())
            .env("HOME", self.tmp.path())
            .env("YOTO_CLI_API_URL", &url)
            .env("YOTO_CLI_AUTH_URL", &url)
            .env("YOTO_CLI_TOKEN_FILE", self.tmp.path().join("tokens.json"))
            .env("YOTO_CLI_CONFIG_DIR", self.tmp.path().join("config"))
            .env_remove("YOTO_CLIENT_ID")
            .output()
            .expect("spawn binary");
        let unknown = self.state().unknown.clone();
        assert!(
            unknown.is_empty(),
            "requests the fake does not serve: {unknown:?}"
        );
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    pub fn ok(&self, args: &[&str]) -> Value {
        let (code, stdout, stderr) = self.run(args);
        assert_eq!(code, 0, "{args:?}: {stderr}");
        serde_json::from_str(&stdout).unwrap()
    }

    /// The human-readable output of a command that must succeed.
    pub fn text(&self, args: &[&str]) -> String {
        let (code, stdout, stderr) = self.run_as("text", args);
        assert_eq!(code, 0, "{args:?}: {stderr}");
        stdout
    }

    /// Run a command that must fail; returns the error kind.
    pub fn fails(&self, args: &[&str]) -> String {
        let (code, stdout, stderr) = self.run(args);
        assert_ne!(code, 0, "{args:?}: {stdout}");
        let last = stderr.lines().last().expect("an error line");
        let envelope: Value = serde_json::from_str(last).expect("error envelope");
        envelope["error"]["kind"].as_str().unwrap().to_string()
    }

    /// A folder holding one MP3 per `(file name, content)`.
    pub fn folder(&self, name: &str, files: &[(&str, &str)]) -> String {
        let dir = self.tmp.path().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, content) in files {
            std::fs::write(Path::new(&dir).join(file), format!("ID3\x04\x00{content}")).unwrap();
        }
        dir.to_str().unwrap().to_string()
    }
}

fn query(req: &Request, name: &str) -> Option<String> {
    let (_, q) = req.path_and_query().split_once('?')?;
    q.split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

fn not_found() -> (usize, Value) {
    (404, json!({"error": {"message": "not found"}}))
}

fn handle(state: &mut State, base: &str, req: &Request) -> (usize, Value) {
    let method = req.method().to_string();
    let path = req.path().to_string();
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let body = req.body().expect("request body").clone();

    // The signed upload URL takes no bearer token.
    if let ("PUT", ["put", sha]) = (method.as_str(), parts.as_slice()) {
        let digest = <sha2::Sha256 as sha2::Digest>::digest(&body);
        let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        if actual != *sha {
            return (400, json!({"error": {"message": "checksum mismatch"}}));
        }
        state.audio.insert(sha.to_string(), body.len());
        return (200, json!({}));
    }
    if req
        .header("authorization")
        .first()
        .is_none_or(|v| v.as_bytes() != b"Bearer tok")
    {
        return (401, json!({"error": {"message": "unauthorized"}}));
    }

    match (method.as_str(), parts.as_slice()) {
        ("GET", ["content", "mine"]) => {
            let cards: Vec<Value> = state
                .cards
                .iter()
                .map(|c| {
                    json!({"cardId": c["cardId"], "title": c["title"],
                           "metadata": c["metadata"]})
                })
                .collect();
            (200, json!({"cards": cards}))
        }
        ("GET", ["content", id]) => {
            match state.reads_allowed.as_mut() {
                Some(0) => return (403, json!({"error": {"message": "read refused"}})),
                Some(left) => *left -= 1,
                None => {}
            }
            match state.cards.iter().find(|c| c["cardId"] == *id) {
                Some(card) => (200, json!({"card": card})),
                None => not_found(),
            }
        }
        ("DELETE", ["content", id]) => {
            let before = state.cards.len();
            state.cards.retain(|c| c["cardId"] != *id);
            if state.cards.len() == before {
                not_found()
            } else {
                (200, json!({}))
            }
        }
        ("POST", ["content"]) => {
            let mut card: Value = serde_json::from_slice(&body).expect("card JSON");
            card["userId"] = json!(OWNER);
            card["updatedAt"] = json!(SERVER_TIME);
            if card.get("createdAt").is_none() {
                card["createdAt"] = json!(SERVER_TIME);
            }
            match card.get("cardId").cloned() {
                Some(id) => match state.cards.iter_mut().find(|c| c["cardId"] == id) {
                    Some(stored) => *stored = card.clone(),
                    None => return not_found(),
                },
                None => {
                    state.created += 1;
                    card["cardId"] = json!(format!("new{:02}", state.created));
                    state.cards.push(card.clone());
                }
            }
            (200, json!({"card": card}))
        }
        ("GET", ["media", "transcode", "audio", "uploadUrl"]) => {
            if let Some((id, title)) = state.rename_during_upload.take() {
                let card = state.cards.iter_mut().find(|c| c["cardId"] == id.as_str());
                card.expect("card to rename")["title"] = json!(title);
            }
            if let Some((id, text)) = state.describe_during_upload.take() {
                let card = state.cards.iter_mut().find(|c| c["cardId"] == id.as_str());
                card.expect("card to describe")["metadata"]["description"] = json!(text);
            }
            let sha = query(req, "sha256").expect("sha256");
            let url = (!state.audio.contains_key(&sha)).then(|| format!("{base}/put/{sha}"));
            (200, json!({"upload": {"uploadId": sha, "uploadUrl": url}}))
        }
        ("GET", ["media", "upload", sha, "transcoded"]) => match state.audio.get(*sha) {
            Some(len) => (
                200,
                json!({"transcode": {"transcodedSha256": format!("t-{sha}"), "transcodedInfo":
                    {"duration": 30.0, "fileSize": len, "channels": "stereo", "format": "aac"}}}),
            ),
            None => not_found(),
        },
        ("POST", ["media", "coverImage", "user", "me", "upload"]) => {
            state.covers += 1;
            let url = format!("https://cdn.example.com/upload{}.png", state.covers);
            (200, json!({"coverImage": {"mediaUrl": url}}))
        }
        _ => {
            state.unknown.push(format!("{method} {path}"));
            (501, json!({}))
        }
    }
}
