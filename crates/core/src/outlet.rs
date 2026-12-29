//! What an agent behind its wall may reach, and how much it may use in a day. The proxy asks here before each call, and
//! nothing that the agent does changes the answer.

/// The only port that is open.
const PORT: u16 = 443;
/// Names with these ends belong to the own network or to nobody.
const NOT_PUBLIC: [&str; 6] = ["localhost", "local", "internal", "lan", "home", "arpa"];

/// Says what is wrong with the name of a host in the settings, or `None` if it can be allowed.
pub fn host_problem(host: &str) -> Option<String> {
    let wrong = |why: &str| Some(format!("`{host}` {why}"));
    let is_letter = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let is_part = |part: &str| {
        (1..=63).contains(&part.len())
            && part.chars().all(is_letter)
            && !part.starts_with('-')
            && !part.ends_with('-')
    };
    let last = host.rsplit('.').next().unwrap_or_default();
    if NOT_PUBLIC.contains(&last) {
        return wrong("is a name of the own network, which no agent reaches");
    }
    if host.len() > 253 || !host.contains('.') || !host.split('.').all(is_part) {
        return wrong("is no name of a host: write it whole and in small letters, such as `api.example.com`");
    }
    if last.starts_with(|c: char| c.is_ascii_digit()) {
        return wrong("is an address: write the name of the host");
    }
    None
}

/// Whether an agent may call this host. Only port 443 is open, and a name counts only as it stands in the settings.
pub fn may_reach(host: &str, port: u16, allowed: &[String]) -> bool {
    port == PORT && allowed.iter().any(|name| name.eq_ignore_ascii_case(host))
}

/// What an agent used on one day. What is set aside for a call counts at once, so a call that nobody hears of again
/// stays counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    /// Such as `2026-12-28`, in UTC.
    pub day: String,
    /// The tokens of this day.
    pub tokens: u64,
    /// The calls of this day that failed at the model before an answer began.
    pub failed: u32,
}

/// What was set aside for one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aside {
    day: String,
    tokens: u64,
}

impl Used {
    /// Sets aside the most that a call can use, or gives `None` if the day has no room for it. A clock that was set back
    /// gives no new day.
    pub fn set_aside(&mut self, today: &str, most: u64, limit: u64) -> Option<Aside> {
        let before = if today > self.day.as_str() { 0 } else { self.tokens };
        let after = before.checked_add(most).filter(|after| *after <= limit)?;
        if today > self.day.as_str() {
            today.clone_into(&mut self.day);
            self.failed = 0;
        }
        self.tokens = after;
        Some(Aside { day: self.day.clone(), tokens: most })
    }

    /// Replaces what was set aside by what the model counted. Without a count, all of it stays used. A call counts on the
    /// day on which it began.
    pub fn settle(&mut self, aside: Aside, counted: Option<u64>) {
        if let Some(counted) = counted
            && aside.day == self.day
        {
            self.tokens = self.tokens.saturating_sub(aside.tokens).saturating_add(counted);
        }
    }

    /// Gives back what was set aside for a call that failed at the model before an answer began, and counts the failure.
    pub fn fail(&mut self, aside: &Aside) {
        if aside.day == self.day {
            self.tokens = self.tokens.saturating_sub(aside.tokens);
            self.failed = self.failed.saturating_add(1);
        }
    }
}

/// The most tokens that a call can use: those that it sends, of which none is shorter than a byte, and those that it
/// lets the model write.
pub fn most_tokens(sent_bytes: usize, most_written: u64) -> u64 {
    u64::try_from(sent_bytes).unwrap_or(u64::MAX).saturating_add(most_written)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-28";

    #[test]
    fn only_a_whole_name_can_be_allowed() {
        for good in ["api.deepseek.com", "a-b.example", "registry.npmjs.org"] {
            assert_eq!(host_problem(good), None, "{good}");
        }
        let long = format!("{}.example", "a".repeat(64));
        for bad in [
            "",
            "*",
            "*.example",
            "localhost",
            "a..example",
            ".example",
            "a.example.",
            "-a.example",
            "a-.example",
            "https://a.example",
            "a.example:443",
            "a.example/b",
            "A.example",
            "a b.example",
            "10.0.0.1",
            "[::1]",
            "0x7f.1",
            "a.123",
            "ä.example",
            "printer.local",
            "db.internal",
            "a.localhost",
            &long,
        ] {
            assert!(host_problem(bad).is_some_and(|why| why.contains(bad)), "{bad} is taken");
        }
    }

    #[test]
    fn a_host_is_reached_only_as_it_is_named() {
        let allowed = ["api.deepseek.com".to_owned()];
        for (host, port, may) in [
            ("api.deepseek.com", 443, true),
            ("API.DeepSeek.com", 443, true),
            ("api.deepseek.com", 80, false),
            ("api.deepseek.com", 22, false),
            ("deepseek.com", 443, false),
            ("x.api.deepseek.com", 443, false),
            ("api.deepseek.com.evil.example", 443, false),
            ("api.deepseek.com.", 443, false),
            ("evil.example", 443, false),
            ("", 443, false),
        ] {
            assert_eq!(may_reach(host, port, &allowed), may, "{host}:{port}");
        }
        assert!(!may_reach("api.deepseek.com", 443, &[]));
    }

    #[test]
    fn a_call_is_counted_before_it_is_made() {
        let mut used = Used::default();
        let first = used.set_aside(DAY, 60, 100).unwrap();
        assert_eq!((used.day.as_str(), used.tokens), (DAY, 60));
        assert_eq!(used.set_aside(DAY, 41, 100), None);
        assert_eq!(used.tokens, 60, "a call that was refused costs nothing");
        used.settle(first, Some(10));
        assert_eq!(used.tokens, 10);
        assert!(used.set_aside(DAY, 90, 100).is_some());
        assert_eq!(used.set_aside(DAY, 1, 100), None);
    }

    #[test]
    fn a_failed_call_gives_its_tokens_back_and_is_counted() {
        let mut used = Used::default();
        let (one, two) = (used.set_aside(DAY, 60, 100).unwrap(), used.set_aside(DAY, 30, 100).unwrap());
        used.fail(&one);
        assert_eq!((used.tokens, used.failed), (30, 1));
        // The next day begins with nothing, and a late failure of the day before changes nothing there.
        assert!(used.set_aside("2026-12-29", 10, 100).is_some());
        assert_eq!((used.tokens, used.failed), (10, 0));
        used.fail(&two);
        assert_eq!((used.tokens, used.failed), (10, 0));
    }

    #[test]
    fn without_a_count_all_that_was_set_aside_is_used() {
        let mut used = Used::default();
        let aside = used.set_aside(DAY, 60, 100).unwrap();
        used.settle(aside, None);
        assert_eq!(used.tokens, 60);
        // A model that counts more than could be is believed.
        let aside = used.set_aside(DAY, 10, 100).unwrap();
        used.settle(aside, Some(25));
        assert_eq!(used.tokens, 85);
    }

    #[test]
    fn a_new_day_begins_at_nothing_and_no_day_comes_back() {
        let mut used = Used::default();
        let late = used.set_aside(DAY, 100, 100).unwrap();
        assert!(used.set_aside("2026-12-29", 30, 100).is_some());
        // The call from yesterday ends today, and changes nothing of today.
        used.settle(late, Some(1));
        assert_eq!((used.day.as_str(), used.tokens), ("2026-12-29", 30));
        // A clock that is set back gives no second day.
        assert_eq!(used.set_aside(DAY, 80, 100), None);
        assert_eq!(used.day, "2026-12-29");
    }

    #[test]
    fn numbers_without_end_do_not_come_round() {
        let mut used = Used { day: DAY.into(), tokens: 5, failed: 0 };
        assert_eq!(used.set_aside(DAY, u64::MAX, u64::MAX - 1), None);
        assert_eq!(most_tokens(10, u64::MAX), u64::MAX);
        assert_eq!(most_tokens(1000, 32_000), 33_000);
    }
}
