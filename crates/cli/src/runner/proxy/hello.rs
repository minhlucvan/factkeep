//! The first words of a tunnel. Many hosts can share one address, and the name in here is what such an address goes by. So
//! it has to be the host that was allowed.
//!
//! What is said after it is hidden from the proxy. `docs/limits.md` says what that leaves open.

use std::io::Read;

/// So long may the first words be.
const MOST: usize = 64 * 1024;
/// The longest record of TLS.
const LONGEST: usize = 16 * 1024 + 256;
const HANDSHAKE: u8 = 22;
const CLIENT_HELLO: u8 = 1;
const SERVER_NAME: usize = 0;
/// A second name, which only the other side can read.
const ENCRYPTED_HELLO: usize = 0xfe0d;

/// Reads the first words, and gives them if they ask for this host.
pub fn to(host: &str, from: &mut impl Read) -> Result<Vec<u8>, String> {
    let (raw, name) = read(from)?;
    if name.eq_ignore_ascii_case(host) {
        return Ok(raw);
    }
    Err(format!("a tunnel to `{host}` asked for `{name}` in it"))
}

/// All bytes as they came, and the name of the host in them.
fn read(from: &mut impl Read) -> Result<(Vec<u8>, String), String> {
    let (mut raw, mut said) = (Vec::new(), Vec::new());
    loop {
        let mut head = [0; 5];
        from.read_exact(&mut head).map_err(|_| "a tunnel ended before its first words")?;
        let [kind, version, _, high, low] = head;
        let size = usize::from(u16::from_be_bytes([high, low]));
        if kind != HANDSHAKE || version != 3 || !(1..=LONGEST).contains(&size) || raw.len() + size > MOST {
            return Err("a tunnel did not begin with TLS".into());
        }
        let mut part = vec![0; size];
        from.read_exact(&mut part).map_err(|_| "a tunnel ended in its first words")?;
        raw.extend(head);
        raw.extend(&part);
        said.extend(part);
        let mut rest = Part(&said);
        if rest.number(1) != Some(CLIENT_HELLO.into()) {
            return Err("a tunnel did not begin with TLS".into());
        }
        // It can come in more than one record.
        let Some(hello) = rest.with_size(3) else { continue };
        let name = name_in(hello).filter(|_| rest.0.is_empty());
        return name.map(|name| (raw, name)).ok_or_else(|| "a tunnel did not name its host openly".into());
    }
}

/// Bytes that are read from the front.
struct Part<'a>(&'a [u8]);

impl<'a> Part<'a> {
    fn take(&mut self, size: usize) -> Option<&'a [u8]> {
        let (part, rest) = self.0.split_at_checked(size)?;
        self.0 = rest;
        Some(part)
    }

    /// A number of so many bytes.
    fn number(&mut self, bytes: usize) -> Option<usize> {
        Some(self.take(bytes)?.iter().fold(0, |sum, byte| sum << 8 | usize::from(*byte)))
    }

    /// Bytes whose size stands before them, in so many bytes.
    fn with_size(&mut self, bytes: usize) -> Option<&'a [u8]> {
        let size = self.number(bytes)?;
        self.take(size)
    }
}

/// The one name that this asks for. Without one, with two, or with a hidden one there is none.
fn name_in(hello: &[u8]) -> Option<String> {
    let mut hello = Part(hello);
    // The version and the random bytes, the session, the ciphers and the compressions.
    hello.take(2 + 32)?;
    hello.with_size(1)?;
    hello.with_size(2)?;
    hello.with_size(1)?;
    let mut more = Part(hello.with_size(2)?);
    let mut found = None;
    while !more.0.is_empty() {
        let kind = more.number(2)?;
        let body = more.with_size(2)?;
        match kind {
            ENCRYPTED_HELLO => return None,
            SERVER_NAME => {
                let mut names = Part(Part(body).with_size(2)?);
                let is_host = names.number(1)? == 0;
                let name = String::from_utf8(names.with_size(2)?.to_vec()).ok()?;
                if !is_host || !names.0.is_empty() || found.replace(name).is_some() {
                    return None;
                }
            }
            _ => {}
        }
    }
    found.filter(|_| hello.0.is_empty())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn sized(bytes: usize, body: &[u8]) -> Vec<u8> {
        let size = (body.len() as u32).to_be_bytes();
        [&size[4 - bytes..], body].concat()
    }

    fn extension(kind: u16, body: &[u8]) -> Vec<u8> {
        [&kind.to_be_bytes()[..], &sized(2, body)].concat()
    }

    fn named(name: &str) -> Vec<u8> {
        extension(0, &sized(2, &[&[0][..], &sized(2, name.as_bytes())].concat()))
    }

    /// The words of a program that begins TLS with these extensions, in records of at most this size.
    fn hello(extensions: &[Vec<u8>], most: usize) -> Vec<u8> {
        let body = [&[3, 3][..], &[7; 32], &sized(1, &[]), &sized(2, &[19, 1]), &sized(1, &[0])].concat();
        let body = [body, sized(2, &extensions.concat())].concat();
        let whole = [&[CLIENT_HELLO][..], &sized(3, &body)].concat();
        whole.chunks(most).flat_map(|part| [&[HANDSHAKE, 3, 1][..], &sized(2, part)].concat()).collect()
    }

    /// What a program says first that asks for this host.
    pub fn for_host(name: &str) -> Vec<u8> {
        hello(&[extension(10, &[0, 2, 0, 29]), named(name)], LONGEST)
    }

    #[test]
    fn only_the_allowed_host_can_be_asked_for() {
        let good = for_host("a.example");
        assert_eq!(to("a.example", &mut &*good), Ok(good.clone()));
        assert_eq!(to("A.example", &mut &*good), Ok(good.clone()));
        // What comes after it stays where it is.
        let long = [&*good, b"more"].concat();
        let mut from = &*long;
        assert_eq!(to("a.example", &mut from), Ok(good));
        assert_eq!(from, b"more");
        let parts = hello(&[named("a.example")], 20);
        assert_eq!(to("a.example", &mut &*parts), Ok(parts.clone()), "in more than one record");

        let hidden = extension(0xfe0d, &[0; 40]);
        for (bad, why) in [
            (for_host("b.example"), "asked for `b.example`"),
            (hello(&[], LONGEST), "did not name its host"),
            (hello(&[named("a.example"), named("b.example")], LONGEST), "did not name its host"),
            (hello(&[named("a.example"), hidden], LONGEST), "did not name its host"),
            (b"GET / HTTP/1.1\r\n\r\n".to_vec(), "did not begin with TLS"),
            (b"SSH-2.0-x\r\n".to_vec(), "did not begin with TLS"),
            (long[..30].to_vec(), "ended"),
            (Vec::new(), "ended"),
        ] {
            let said = to("a.example", &mut &*bad).unwrap_err();
            assert!(said.contains(why), "{why}: {said}");
        }
    }
}
