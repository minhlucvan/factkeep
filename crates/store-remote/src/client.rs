use std::fmt;
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use factkeep_contract::Author;
use factkeep_contract::wire::{PROTOCOL, PROTOCOL_HEADER, Refusal};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::{Response, Uri};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Body, SendBody};

use crate::lenient;

/// How long to wait for a connection.
const CONNECT: Duration = Duration::from_secs(15);
/// How long a server may be silent. An inbox waits up to 60 seconds for news.
const SILENCE: Duration = Duration::from_secs(90);
/// Connections that were quiet for longer are not used again: the server closes them after 20 seconds.
const QUIET: Duration = Duration::from_secs(10);
/// The most that an answer in JSON may have.
const MOST_ANSWER: u64 = 512 * 1024 * 1024;
/// How often a busy server is asked before giving up.
const TRIES: u32 = 6;

/// Asks one server, with one key. The key goes nowhere else: no redirect is followed, and without TLS only this
/// computer is asked.
#[derive(Clone)]
pub struct Client {
    agent: Agent,
    /// Without a `/` at the end.
    address: String,
    /// Without one, only what is open to everybody answers.
    bearer: Option<String>,
    instance: Option<String>,
    model: Option<String>,
}

impl fmt::Debug for Client {
    /// Without the key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client").field("address", &self.address).finish_non_exhaustive()
    }
}

fn refusal(code: &str, message: String) -> Box<Refusal> {
    Box::new(Refusal { code: code.into(), message, current: None, store: None, taken: None })
}

/// Checks an address, and says whether it is this computer.
fn check(address: &str) -> Result<bool, String> {
    // What is wrong may hold a password, so the address is not repeated.
    let uri: Uri = address.parse().map_err(|_| {
        "this is not the address of a server: write it like `https://facts.example.com`".to_owned()
    })?;
    let host = uri.host().unwrap_or_default();
    let named = uri.authority().is_some_and(|all| all.as_str().contains('@'));
    if named || uri.query().is_some() || address.contains('#') || host.is_empty() {
        return Err("write only `https://`, the name of the server, and a path if it has one".into());
    }
    let here = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
    match uri.scheme_str() {
        Some("https") => Ok(false),
        Some("http") if here => Ok(true),
        Some("http") => Err(format!(
            "`http://{host}` would send your key through the network in the open: use `https://`"
        )),
        _ => Err("the address of a server begins with `https://`".into()),
    }
}

impl Client {
    /// A client for the server at this address, such as `https://facts.example.com`. `instance` names the running
    /// copy, and `model` the model, as far as the caller knows. The error says what is wrong with them.
    pub fn new(address: &str, key: &str, instance: &str, model: Option<&str>) -> Result<Self, String> {
        if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err("this is not a key: a key begins with `fk_` and has no spaces".into());
        }
        for name in [Some(instance), model].into_iter().flatten() {
            if !Author::fits(name) || !name.is_ascii() {
                return Err(format!(
                    "{name:?} is no name for an instance or a model: use 1 to 200 plain letters"
                ));
            }
        }
        let mut client = Self::without_key(address)?;
        client.bearer = Some(format!("Bearer {key}"));
        client.instance = Some(instance.to_owned());
        client.model = model.map(str::to_owned);
        Ok(client)
    }

    /// A client that asks to join, and has no key yet.
    pub fn without_key(address: &str) -> Result<Self, String> {
        let here = check(address)?;
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
            // The certificates that this computer trusts, so that a company can use its own.
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let mut config = Agent::config_builder()
            .tls_config(tls)
            .https_only(!here)
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(CONNECT))
            .timeout_per_read(Some(SILENCE))
            .timeout_per_write(Some(SILENCE))
            .max_idle_age(QUIET)
            .user_agent(concat!("factkeep/", env!("CARGO_PKG_VERSION")));
        if here {
            // A proxy is another computer.
            config = config.proxy(None);
        }
        Ok(Self {
            agent: config.build().new_agent(),
            address: address.trim_end_matches('/').to_owned(),
            bearer: None,
            instance: None,
            model: None,
        })
    }

    /// Where the server is.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Reads what is at a path.
    pub fn get<A: DeserializeOwned>(&self, path: &str) -> Result<A, Box<Refusal>> {
        self.json(self.send("GET", path, None, None, NOTHING_CHANGES)?)
    }

    /// Reads the text of a page, which the server makes for whoever does not ask for HTML.
    pub fn page(&self, path: &str) -> Result<String, Box<Refusal>> {
        let mut answer = self.good(self.send("GET", path, None, None, NOTHING_CHANGES)?)?;
        let kind =
            answer.headers().get("content-type").and_then(|kind| kind.to_str().ok()).unwrap_or_default();
        if !kind.starts_with("text/markdown") && !kind.starts_with("text/plain") {
            let help = format!(
                "{} has no text at this address: give the address of a page. A server from before has no texts: \
                 there, use `factkeep get KEY`",
                self.address
            );
            return Err(refusal("network", help));
        }
        let text = answer.body_mut().with_config().limit(MOST_ANSWER).read_to_string();
        text.map_err(|error| {
            refusal("network", format!("a page of {} cannot be read: {error}", self.address))
        })
    }

    /// Asks something that changes nothing.
    pub fn ask<Q: Serialize, A: DeserializeOwned>(&self, path: &str, ask: &Q) -> Result<A, Box<Refusal>> {
        self.post(path, ask, NOTHING_CHANGES)
    }

    /// Asks for something that changes the server.
    pub fn tell<Q: Serialize, A: DeserializeOwned>(&self, path: &str, tell: &Q) -> Result<A, Box<Refusal>> {
        self.post(path, tell, "It may have been written all the same: look before you do it again")
    }

    fn post<Q: Serialize, A: DeserializeOwned>(
        &self,
        path: &str,
        ask: &Q,
        if_lost: &str,
    ) -> Result<A, Box<Refusal>> {
        let body = serde_json::to_vec(ask).map_err(|error| refusal("invalid", error.to_string()))?;
        self.json(self.send("POST", path, Some(&mut Again(&body)), Some(body.len() as u64), if_lost)?)
    }

    /// Whether the server has a file, by its SHA-256.
    pub fn has_file(&self, sha256: &str) -> Result<bool, Box<Refusal>> {
        let answer = self.send("HEAD", &format!("/v1/files/{sha256}"), None, None, NOTHING_CHANGES)?;
        match answer.status().as_u16() {
            404 => Ok(false),
            _ => self.good(answer).map(|_| true),
        }
    }

    /// Sends a file of this size. The server refuses it if its bytes have another SHA-256.
    pub fn send_file(&self, sha256: &str, size: u64, from: &mut dyn Read) -> Result<(), Box<Refusal>> {
        let path = format!("/v1/files/{sha256}");
        let again = "Nothing is lost: do it again";
        self.good(self.send("PUT", &path, Some(&mut Once(from)), Some(size), again)?).map(|_| ())
    }

    /// Brings a file. Whoever asks checks its bytes, because they came from another computer.
    pub fn fetch_file(&self, sha256: &str, into: &mut dyn Write) -> Result<(), Box<Refusal>> {
        let answer = self.send("GET", &format!("/v1/files/{sha256}"), None, None, NOTHING_CHANGES)?;
        let mut answer = self.good(answer)?;
        io::copy(&mut answer.body_mut().as_reader(), into)
            .map(|_| ())
            .map_err(|error| refusal("network", format!("a file from {} ended early: {error}", self.address)))
    }

    /// Sends a request, and again if the server is too busy to begin with it.
    fn send(
        &self,
        method: &str,
        path: &str,
        mut body: Option<&mut dyn Given>,
        size: Option<u64>,
        if_lost: &str,
    ) -> Result<Response<Body>, Box<Refusal>> {
        for tried in 1.. {
            let mut request =
                ureq::http::Request::builder().method(method).uri(format!("{}{path}", self.address));
            request = request.header(PROTOCOL_HEADER, PROTOCOL);
            let said = [
                ("Authorization", &self.bearer),
                ("X-Factkeep-Instance", &self.instance),
                ("X-Factkeep-Model", &self.model),
            ];
            for (name, value) in said {
                if let Some(value) = value {
                    request = request.header(name, value);
                }
            }
            if let Some(size) = size {
                let kind = if method == "POST" { "application/json" } else { "application/octet-stream" };
                request = request.header("Content-Type", kind).header("Content-Length", size);
            }
            let wrong = |error: String| refusal("invalid", error);
            let answer = match body.as_mut().and_then(|body| body.reader()) {
                Some(mut reader) => {
                    let body = SendBody::from_reader(&mut reader);
                    self.agent.run(request.body(body).map_err(|error| wrong(error.to_string()))?)
                }
                None => self.agent.run(request.body(()).map_err(|error| wrong(error.to_string()))?),
            };
            let answer = answer.map_err(|error| self.lost(&error, if_lost))?;
            let busy = matches!(answer.status().as_u16(), 429 | 503);
            let again = body.as_mut().is_none_or(|body| body.again());
            if !busy || !again || tried == TRIES {
                return Ok(answer);
            }
            let after =
                answer.headers().get("retry-after").and_then(|after| after.to_str().ok()?.parse().ok());
            sleep(Duration::from_secs(after.unwrap_or(1).min(30)));
        }
        Err(refusal("busy", format!("{} is too busy: try again later", self.address)))
    }

    fn lost(&self, error: &ureq::Error, if_lost: &str) -> Box<Refusal> {
        use ureq::Error::{ConnectionFailed, HostNotFound};
        let never_there = match error {
            HostNotFound | ConnectionFailed => true,
            ureq::Error::Io(error) => error.kind() == io::ErrorKind::ConnectionRefused,
            _ => false,
        };
        let next = if never_there { "Check the address, and whether the server runs" } else { if_lost };
        let next = if next.is_empty() { "Try again" } else { next };
        refusal("network", format!("{} gave no answer: {error}. {next}", self.address))
    }

    /// The answer, or the refusal in it.
    fn good(&self, mut answer: Response<Body>) -> Result<Response<Body>, Box<Refusal>> {
        let status = answer.status();
        if status.is_success() {
            return Ok(answer);
        }
        if status.is_redirection() {
            return Err(refusal(
                "network",
                format!(
                    "{} sends its callers elsewhere, and your key is not sent there: log in with the address that \
                     the person who runs it gives you",
                    self.address
                ),
            ));
        }
        let said = answer.body_mut().with_config().limit(MOST_ANSWER).read_to_vec().unwrap_or_default();
        Err(lenient::read(&said).map(Box::new).unwrap_or_else(|_| {
            let what = format!("{} answered {status}, and not as a Factkeep server does", self.address);
            refusal("network", format!("{what}: check the address, or tell the person who runs it"))
        }))
    }

    fn json<A: DeserializeOwned>(&self, answer: Response<Body>) -> Result<A, Box<Refusal>> {
        let mut answer = self.good(answer)?;
        let wrong = |error: String| {
            let what = format!("the answer of {} cannot be read: {error}", self.address);
            refusal("network", format!("{what}. Is it a Factkeep server of this version?"))
        };
        let said = answer.body_mut().with_config().limit(MOST_ANSWER).read_to_vec();
        let said = said.map_err(|error| wrong(error.to_string()))?;
        lenient::read(&said).map_err(|error| wrong(error.to_string()))
    }
}

const NOTHING_CHANGES: &str = "";

/// The body of a request, which a busy server may want a second time.
trait Given {
    fn reader(&mut self) -> Option<Box<dyn Read + '_>>;
    fn again(&self) -> bool;
}

struct Again<'a>(&'a [u8]);
struct Once<'a>(&'a mut dyn Read);

impl Given for Again<'_> {
    fn reader(&mut self) -> Option<Box<dyn Read + '_>> {
        Some(Box::new(self.0))
    }
    fn again(&self) -> bool {
        true
    }
}

impl Given for Once<'_> {
    fn reader(&mut self) -> Option<Box<dyn Read + '_>> {
        Some(Box::new(&mut *self.0))
    }
    fn again(&self) -> bool {
        false
    }
}
