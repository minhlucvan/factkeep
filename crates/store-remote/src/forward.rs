use std::fmt;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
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

/// Whether an address is on the open internet. All others belong to this computer, its network or nobody.
pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => address.to_ipv4_mapped().map_or_else(|| is_public_v6(address), is_public_v4),
    }
}

fn is_public_v4(address: Ipv4Addr) -> bool {
    !matches!(
        address.octets(),
        [0 | 10 | 127 | 224..=255, ..]
            | [100, 64..=127, ..]
            | [169, 254, ..]
            | [172, 16..=31, ..]
            | [192, 0, 0 | 2, _]
            | [192, 88, 99, _]
            | [192, 168, ..]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
    )
}

/// Only 2000::/3 is given out. In it, some parts are for examples, and some carry an old address inside.
fn is_public_v6(address: Ipv6Addr) -> bool {
    let [first, second, ..] = address.segments();
    let is_special = first == 0x2001 && (second < 0x0200 || second == 0x0db8)
        || first == 0x2002
        || first == 0x3fff && second < 0x1000;
    first & 0xe000 == 0x2000 && !is_special
}

/// How one [`Forward`] waits, and whether it may call a provider at a loopback address.
#[derive(Clone, Debug)]
pub struct ForwardOptions {
    /// How long to wait for a connection.
    pub connect: Duration,
    /// How long the other side may be silent.
    pub silence: Duration,
    /// How long the other side may take before its answer begins. `None` leaves only `silence`.
    pub answer: Option<Duration>,
    /// Whether a provider at a loopback address may be called. The runner's proxy leaves this off, so an agent reaches
    /// its model only where the computer says. The router turns it on for providers that a person named on this computer.
    pub local: bool,
}

impl Default for ForwardOptions {
    fn default() -> Self {
        Self { connect: CONNECT, silence: SILENCE, answer: None, local: false }
    }
}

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

impl Lost {
    /// Whether the call can have reached the other side before it went wrong.
    pub fn went_out(&self) -> bool {
        self.went_out
    }
}

/// Looks a name up, and gives its addresses only if each of them may be called. The connection goes to these, so a name
/// that changes its address afterwards changes nothing.
#[derive(Debug)]
struct Only {
    may: May,
    /// Whether an address of this computer may be called, for a provider that a person named here.
    loopback: bool,
}

impl Only {
    fn allows(&self, address: IpAddr) -> bool {
        let is_loopback = match address {
            IpAddr::V4(address) => address.is_loopback(),
            IpAddr::V6(address) => {
                address.is_loopback() || address.to_ipv4_mapped().is_some_and(|address| address.is_loopback())
            }
        };
        (self.loopback && is_loopback) || (self.may)(address)
    }
}

impl Resolver for Only {
    fn resolve(
        &self,
        uri: &Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = DefaultResolver::default().resolve(uri, config, timeout)?;
        if found.iter().all(|address| self.allows(address.ip())) {
            Ok(found)
        } else {
            Err(ureq::Error::HostNotFound)
        }
    }
}

impl Forward {
    /// Everything goes to this address and a path below it, with these headers. The error never repeats a header.
    pub fn new(address: &str, may: May, adds: Vec<(&'static str, String)>) -> Result<Self, String> {
        Self::with_options(address, may, adds, ForwardOptions::default())
    }

    /// The same, with its own waits and whether it may call a provider at a loopback address.
    pub fn with_options(
        address: &str,
        may: May,
        adds: Vec<(&'static str, String)>,
        options: ForwardOptions,
    ) -> Result<Self, String> {
        let is_whole = |uri: &Uri| uri.host().is_some_and(|host| !host.is_empty()) && uri.query().is_none();
        let uri: Option<Uri> = address.parse().ok().filter(is_whole);
        // Without TLS the key would lie open on the way. Whether an address without it may be called at all, `may` says.
        let is_local = |uri: &Uri| matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
        let local = uri.as_ref().is_some_and(is_local);
        let good = uri.as_ref().is_some_and(|uri| match uri.scheme_str() {
            Some("https") => true,
            Some("http") => is_local(uri),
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
        let mut builder = Agent::config_builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(options.connect))
            .timeout_per_read(Some(options.silence))
            .timeout_per_write(Some(options.silence))
            // A setting of the computer must not send the key past the look at the address.
            .proxy(None)
            .user_agent(concat!("factkeep/", env!("CARGO_PKG_VERSION")));
        if let Some(answer) = options.answer {
            builder = builder.timeout_recv_response(Some(answer));
        }
        let config = builder.build();
        let only = Only { may, loopback: options.local && local };
        let agent = Agent::with_parts(config, DefaultConnector::default(), only);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_address_of_this_computer_or_its_network_is_public() {
        for public in ["1.1.1.1", "8.8.8.8", "172.32.0.1", "100.128.0.1", "2606:4700::1111", "::ffff:1.1.1.1"]
        {
            assert!(is_public(public.parse().unwrap()), "{public}");
        }
        for not in [
            "0.0.0.0",
            "10.1.2.3",
            "100.64.0.1",
            "127.0.0.1",
            "127.9.9.9",
            "169.254.169.254",
            "172.16.0.1",
            "172.31.255.255",
            "192.0.0.1",
            "192.0.2.1",
            "192.88.99.1",
            "192.168.1.1",
            "198.18.0.1",
            "198.19.0.1",
            "198.51.100.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "fe80::1",
            "fc00::1",
            "fd12::1",
            "ff02::1",
            "2001:db8::1",
            "2001::1",
            "2002:7f00:1::",
            "3fff::1",
            "64:ff9b::7f00:1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "::127.0.0.1",
        ] {
            assert!(!is_public(not.parse().unwrap()), "{not}");
        }
    }

    #[test]
    fn the_default_waits_are_those_of_before() {
        let defaults = ForwardOptions::default();
        assert_eq!((defaults.connect, defaults.silence), (CONNECT, SILENCE));
        assert_eq!((defaults.answer, defaults.local), (None, false));
    }
}
