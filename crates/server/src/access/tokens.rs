//! Profile tokens: a small signed phrase that opens one profile's route at the router and nothing else.
//!
//! `fkp_` + base64url(JSON {w, p, a?, exp}) + "." + base64url(HMAC-SHA256(tokenKey, payload)),
//! where tokenKey = HMAC-SHA256(master vault key, "factkeep profile token").

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// How long a profile token works: seven days.
pub(crate) const LASTS_SECONDS: i64 = 7 * 24 * 60 * 60;
const PREFIX: &str = "fkp_";

/// What a profile token names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Claims {
    /// The workspace.
    pub w: String,
    /// The profile's key.
    pub p: String,
    /// The agent that runs, when the runner minted it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    /// When it ends, in seconds since the epoch.
    pub exp: i64,
}

/// Why a profile token does not open a door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TokenProblem {
    /// Not a profile token, or changed in any byte.
    Bad,
    /// It was good and its days are over.
    Ended,
}

/// Makes a profile token that works for seven days.
pub(crate) fn mint(
    token_key: &[u8; 32],
    workspace: &str,
    profile: &str,
    agent: Option<&str>,
    now: i64,
) -> String {
    let claims = Claims {
        w: workspace.to_owned(),
        p: profile.to_owned(),
        a: agent.map(str::to_owned),
        exp: now + LASTS_SECONDS,
    };
    let payload = serde_json::to_vec(&claims).unwrap_or_default();
    let body = URL_SAFE_NO_PAD.encode(&payload);
    let mac = sign(token_key, body.as_bytes());
    format!("{PREFIX}{body}.{}", URL_SAFE_NO_PAD.encode(mac))
}

/// Checks a token and gives what it names. A token changed in any byte, or past its day, is refused.
pub(crate) fn verify(token: &str, token_key: &[u8; 32], now: i64) -> Result<Claims, TokenProblem> {
    let Some(rest) = token.strip_prefix(PREFIX) else { return Err(TokenProblem::Bad) };
    let Some((body, mac)) = rest.split_once('.') else { return Err(TokenProblem::Bad) };
    if body.is_empty() || mac.is_empty() || mac.contains('.') {
        return Err(TokenProblem::Bad);
    }
    let Ok(given) = URL_SAFE_NO_PAD.decode(mac) else { return Err(TokenProblem::Bad) };
    let mut checker = Hmac::<Sha256>::new_from_slice(token_key).map_err(|_| TokenProblem::Bad)?;
    checker.update(body.as_bytes());
    if checker.verify_slice(&given).is_err() {
        return Err(TokenProblem::Bad);
    }
    let Ok(payload) = URL_SAFE_NO_PAD.decode(body) else { return Err(TokenProblem::Bad) };
    let Ok(claims) = serde_json::from_slice::<Claims>(&payload) else { return Err(TokenProblem::Bad) };
    if claims.exp <= now {
        return Err(TokenProblem::Ended);
    }
    Ok(claims)
}

fn sign(key: &[u8; 32], bytes: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap_or_else(|_| unreachable!("any key fits HMAC"));
    mac.update(bytes);
    mac.finalize().into_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::seal::MasterKey;

    fn key() -> [u8; 32] {
        MasterKey::from_bytes_for_tests([3_u8; 32]).token_key()
    }

    #[test]
    fn a_token_opens_only_what_it_names() {
        let key = key();
        let token = mint(&key, "acme", "coder", Some("agents/builder"), 1_000);
        assert!(token.starts_with("fkp_"));
        let claims = verify(&token, &key, 1_001).unwrap();
        assert_eq!((claims.w.as_str(), claims.p.as_str()), ("acme", "coder"));
        assert_eq!(claims.a.as_deref(), Some("agents/builder"));
        assert_eq!(verify(&token, &key, 1_000 + LASTS_SECONDS).unwrap_err(), TokenProblem::Ended);
        // Any byte changed is refused.
        for at in [4, token.len() / 2, token.len() - 1] {
            let mut bytes = token.clone().into_bytes();
            bytes[at] = if bytes[at] == b'A' { b'B' } else { b'A' };
            assert_eq!(
                verify(&String::from_utf8(bytes).unwrap(), &key, 1_001).unwrap_err(),
                TokenProblem::Bad
            );
        }
        // Another key does not verify it.
        let other = MasterKey::from_bytes_for_tests([4_u8; 32]).token_key();
        assert_eq!(verify(&token, &other, 1_001).unwrap_err(), TokenProblem::Bad);
        // An access key is no profile token.
        assert_eq!(verify("fk_0123456789", &key, 1_001).unwrap_err(), TokenProblem::Bad);
    }
}
