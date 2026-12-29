//! Whether an agent with a harness may take work, by what was said to it.

use factkeep_contract::{Halt, Heard, Message, Saying};

/// Why the agent takes no work, or `None` if it may. `said` is all that was said to it, the oldest first.
///
/// Words and "go on" end a stop. Only its own computer ends an "off", so nothing that anyone writes does.
pub fn halted<'a>(said: impl IntoIterator<Item = &'a Message>) -> Option<Halt> {
    let mut now: Option<Halt> = None;
    for Message { says, by, at, state } in said {
        let halt = |off, why: &str| {
            let arrived = matches!(state, Heard::Done { .. });
            Some(Halt { off, by: by.clone(), at: *at, why: why.to_owned(), arrived })
        };
        let is_off = now.as_ref().is_some_and(|halt| halt.off);
        match says {
            Saying::Off {} => now = halt(true, ""),
            Saying::On {} => now = None,
            _ if is_off => {}
            Saying::Stop { why } => now = halt(false, why),
            Saying::Words { .. } | Saying::GoOn {} => now = None,
        }
    }
    now
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Timestamp;

    use super::*;

    fn after(all: &[(Saying, bool)]) -> Option<(bool, bool)> {
        let at = Timestamp::from_millis(0).unwrap();
        let message = |(says, done): &(Saying, bool)| Message {
            says: says.clone(),
            by: "people/ana".into(),
            at,
            state: if *done { Heard::Done { at, text: String::new() } } else { Heard::Waits {} },
        };
        let all: Vec<Message> = all.iter().map(message).collect();
        halted(&all).map(|halt| (halt.off, halt.arrived))
    }

    #[test]
    fn a_stop_ends_with_words_and_an_off_only_at_its_computer() {
        let words = || Saying::Words { text: "Hello".into(), now: false };
        let stop = || Saying::Stop { why: "Enough".into() };
        assert_eq!(after(&[]), None);
        assert_eq!(after(&[(stop(), false)]), Some((false, false)));
        assert_eq!(after(&[(stop(), true)]), Some((false, true)));
        assert_eq!(after(&[(stop(), true), (words(), false)]), None);
        assert_eq!(after(&[(stop(), true), (Saying::GoOn {}, false)]), None);
        assert_eq!(after(&[(words(), false), (stop(), false)]), Some((false, false)));
        let off = (Saying::Off {}, true);
        for later in [words(), Saying::GoOn {}, stop()] {
            assert_eq!(after(&[off.clone(), (later, true)]), Some((true, true)));
        }
        assert_eq!(after(&[off, (words(), false), (Saying::On {}, true)]), None);
    }
}
