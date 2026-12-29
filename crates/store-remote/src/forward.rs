use std::fmt;
use std::io::Read;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use ureq::http::{Request, Uri};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Body};

/// How long to wait for a connection.
const CONNECT: Duration = Duration::from_secs(15);
/// How long the other side may be silent. A model can think for minutes before its first word.
const SILENCE: Duration = Duration::from_secs(300);

/// Which addresses may be called.
pub type May = fn(IpAddr) -> bool;

/// Passes the calls of someone who has no key on to one place, and adds the key. No redirect is followed.
pub struct Forward {
    agent: Agent,
    address: String,
    /// With the key.
    adds: Vec<(&'static str, String)>,
}

/// What came back.
pub struct Passed {
    /// Such as 200.
    pub status: u16,
    headers: ureq::http::HeaderMap,
    /// The rest, as it comes in.
    pub body: Box<dyn Read + Send>,
}

/// Why no answer began. The words name no key.
#[derive(Debug)]
pub struct Lost {
    /// For the one who called.
    pub words: String,
    /// The other side may have the call. If not, nothing of it left this computer.
    pub went_out: bool,
}

/// Whether the call can have reached the other side before this went wrong.
fn went_out(error: &ureq::Error) -> bool {
    use std::io::ErrorKind::{
        AddrNotAvailable, ConnectionRefused, HostUnreachable, NetworkDown, NetworkUnreachable,
    };
    use ureq::{Error, Timeout};
    match error {
        Error::HostNotFound
        | Error::ConnectionFailed
        | Error::Timeout(Timeout::Resolve | Timeout::Connect) => false,
        Error::Io(error) => !matches!(
            error.kind(),
            AddrNotAvailable | ConnectionRefused | HostUnreachable | NetworkDown | NetworkUnreachable
        ),
        _ => true,
    }
}

impl fmt::Debug for Forward {
    /// Without the key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Forward").field("address", &self.address).finish_non_exhaustive()
    }
}

impl Passed {
    /// A header, if it is there and is text.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name)?.to_str().ok()
    }
}

/// Looks a name up, and gives its addresses only if each of them may be called. The connection goes to these, so a name
/// that changes its address afterwards changes nothing.
#[derive(Debug)]
struct Only(May);

impl Resolver for Only {
    fn resolve(
        &self,
        uri: &Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = DefaultResolver::default().resolve(uri, config, timeout)?;
        if found.iter().all(|address| (self.0)(address.ip())) {
            Ok(found)
        } else {
            Err(ureq::Error::HostNotFound)
        }
    }
}

impl Forward {
    /// Everything goes to this address and a path below it, with these headers. The error never repeats a header.
    pub fn new(address: &str, may: May, adds: Vec<(&'static str, String)>) -> Result<Self, String> {
        let is_whole = |uri: &Uri| uri.host().is_some_and(|host| !host.is_empty()) && uri.query().is_none();
        let uri: Option<Uri> = address.parse().ok().filter(is_whole);
        // Without TLS the key would lie open on the way. Whether an address without it may be called at all, `may` says.
        let is_local = |uri: &Uri| matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
        let good = uri.is_some_and(|uri| match uri.scheme_str() {
            Some("https") => true,
            Some("http") => is_local(&uri),
            _ => false,
        });
        if !good || address.contains(['@', '#']) {
            return Err("the address must begin with `https://` and the name of a host".into());
        }
        if adds
            .iter()
            .any(|(_, value)| value.is_empty() || !value.bytes().all(|b| (b' '..=b'~').contains(&b)))
        {
            return Err("the key is empty, or has letters that no key has".into());
        }
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(CONNECT))
            .timeout_per_read(Some(SILENCE))
            .timeout_per_write(Some(SILENCE))
            // A setting of the computer must not send the key past the look at the address.
            .proxy(None)
            .user_agent(concat!("factkeep/", env!("CARGO_PKG_VERSION")))
            .build();
        let agent = Agent::with_parts(config, DefaultConnector::default(), Only(may));
        Ok(Self { agent, address: address.trim_end_matches('/').to_owned(), adds })
    }

    /// Passes one call on. `keeps` are the headers of the caller that go along. The error names no key.
    pub fn pass(
        &self,
        method: &str,
        path: &str,
        keeps: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Result<Passed, Lost> {
        let mut request = Request::builder().method(method).uri(format!("{}{path}", self.address));
        for (name, value) in keeps {
            let is_ours = self.adds.iter().any(|(added, _)| added.eq_ignore_ascii_case(name));
            if !is_ours {
                request = request.header(*name, *value);
            }
        }
        for (name, value) in &self.adds {
            request = request.header(*name, value);
        }
        let lost = |error: ureq::Error| Lost {
            words: format!("{} gave no answer: {error}", self.address),
            went_out: went_out(&error),
        };
        let wrong = |_| Lost { words: "this call cannot be passed on".into(), went_out: false };
        let answer = match body {
            Some(body) => self.agent.run(request.body(body).map_err(wrong)?),
            None => self.agent.run(request.body(()).map_err(wrong)?),
        };
        let (parts, body): (_, Body) = answer.map_err(lost)?.into_parts();
        let body = body.into_with_config().limit(u64::MAX).reader();
        Ok(Passed { status: parts.status.as_u16(), headers: parts.headers, body: Box::new(body) })
    }
}
