//! When a trigger asks, and when it stops. The time is always given, so each rule can be tried for any day.

use std::collections::BTreeMap;

use factkeep_contract::{Bundle, Key, On, Timestamp, Tool, Trigger};

use crate::{Brake, brake};

/// So many questions may one trigger ask in a day. A bundle can only say fewer.
pub const MOST_PER_DAY: u32 = 100;
/// After so many failures or refusals in a row, a trigger stops.
pub const MOST_FAILURES: usize = 5;
const LONGEST_QUESTION: usize = 2_000;
const DAY: i64 = 24 * 60 * 60_000;

/// Says what is wrong with a trigger of a bundle that serves this scope, or `None` if it can ask.
pub(crate) fn trigger_problem(
    trigger: &Trigger,
    tools: &BTreeMap<String, Tool>,
    serves: Option<&Key>,
) -> Option<String> {
    let Trigger { on, ask, question, scope, at, per_day } = trigger;
    if !tools.contains_key(ask) {
        return Some(format!("`ask` names `{ask}`, which is no tool of this bundle"));
    }
    if question.trim().is_empty() || question.chars().count() > LONGEST_QUESTION {
        return Some(format!("`question` must have 1 to {LONGEST_QUESTION} characters"));
    }
    if per_day.is_some_and(|most| !(1..=MOST_PER_DAY).contains(&most)) {
        return Some(format!("`per_day` must be 1 to {MOST_PER_DAY}"));
    }
    if *on == On::Time {
        if scope.is_some() {
            return Some("`scope` is for a change or an approval: leave it out".into());
        }
        let good = at.as_deref().is_some_and(|at| minute(at).is_some());
        return (!good).then(|| "`at` must be a time of day in UTC, such as \"07:00\"".into());
    }
    if at.is_some() {
        return Some("`at` is for `on = \"time\"`: leave it out".into());
    }
    let Some(scope) = scope else {
        return Some("it needs a `scope`: say where it looks, such as `shop/prices`".into());
    };
    if scope.as_str().split('/').next() == Some("sys") {
        return Some(format!("`scope` is `{scope}`, and what is below `sys/` belongs to Factkeep"));
    }
    if is_of_a_bundle(scope) {
        return Some(format!(
            "`scope` is `{scope}`, and what lies below `{}/` starts nothing",
            Bundle::FOLDER
        ));
    }
    serves.filter(|serves| !scope.is_within(serves)).map(|serves| {
        format!(
            "`scope` is `{scope}`, which is outside `{serves}`, where the bundle lies: move the bundle up"
        )
    })
}

/// Whether a key belongs to a bundle: its files, or an answer of its tools. A change there starts nothing.
pub fn is_of_a_bundle(key: &Key) -> bool {
    key.as_str().split('/').any(|part| part == Bundle::FOLDER)
}

/// The minute of the day of a text such as `07:00`.
fn minute(at: &str) -> Option<i64> {
    let (hour, minute) = at.split_once(':')?;
    let number = |text: &str, below: i64| {
        let whole = text.len() == 2 && text.bytes().all(|letter| letter.is_ascii_digit());
        text.parse::<i64>().ok().filter(|number| whole && *number < below)
    };
    Some(number(hour, 24)? * 60 + number(minute, 60)?)
}

/// The day of a moment in UTC, such as `2026-12-26`.
pub fn day_of(moment: Timestamp) -> String {
    moment.to_string().chars().take_while(|letter| *letter != 'T').collect()
}

/// The newest day on which this time of day came after `since` and is there `now`. Of several that were missed, only
/// this one counts.
pub fn newest_day(at: &str, since: Timestamp, now: Timestamp) -> Option<String> {
    let now = now.as_millis();
    let today = now - now.rem_euclid(DAY) + minute(at)? * 60_000;
    let newest = if today > now { today - DAY } else { today };
    if newest <= since.as_millis() {
        return None;
    }
    Timestamp::from_millis(newest).ok().map(day_of)
}

/// Why a trigger does not ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Its last questions failed, or people refused the answers. Only a new approval of the bundle ends this.
    Failures,
    /// It asked as often as it may on this day.
    Day,
    /// Too many tasks asked for each other before the event.
    Depth,
}

/// Says whether a trigger may ask once more.
///
/// `ended` says of each question since the approval that is over whether it went well, the oldest first. `asked` counts
/// those of this day, and `above` is the depth of the task whose work was the event, if one was.
pub fn stop(ended: &[bool], asked: u32, per_day: Option<u32>, above: Option<u32>) -> Option<Stop> {
    let last = ended.len().checked_sub(MOST_FAILURES).map(|from| &ended[from..]);
    if last.is_some_and(|last| !last.contains(&true)) {
        Some(Stop::Failures)
    } else if asked >= per_day.unwrap_or(MOST_PER_DAY).min(MOST_PER_DAY) {
        Some(Stop::Day)
    } else if above.is_some_and(|depth| brake(depth, 0, 1) == Some(Brake::Depth)) {
        Some(Stop::Depth)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MOST_DEPTH;

    #[test]
    fn a_time_of_day_comes_once_a_day() {
        let at = |text: &str| text.parse::<Timestamp>().unwrap();
        for (time, since, now, day) in [
            ("07:00", "2026-03-01T06:59:00Z", "2026-03-01T07:00:00Z", Some("2026-03-01")),
            ("07:00", "2026-03-01T07:00:00Z", "2026-03-01T23:59:00Z", None),
            ("07:00", "2026-03-01T06:00:00Z", "2026-03-01T06:59:59Z", None),
            // Of three that were missed, the newest.
            ("07:00", "2026-02-26T09:00:00Z", "2026-03-01T06:00:00Z", Some("2026-02-28")),
            ("00:00", "2026-12-31T12:00:00Z", "2027-01-01T00:00:00Z", Some("2027-01-01")),
            ("23:59", "2026-12-31T12:00:00Z", "2027-01-01T00:00:00Z", Some("2026-12-31")),
            // A clock that went back.
            ("07:00", "2026-03-02T09:00:00Z", "2026-03-01T09:00:00Z", None),
        ] {
            assert_eq!(newest_day(time, at(since), at(now)).as_deref(), day, "{time} {since} {now}");
        }
        for bad in ["7:00", "24:00", "07:60", "0700", "07:00:00", "+7:00", ""] {
            assert!(minute(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn it_stops_at_each_limit() {
        let bad = [false; MOST_FAILURES];
        assert_eq!(stop(&bad, 0, None, None), Some(Stop::Failures));
        assert_eq!(stop(&bad[1..], 0, None, None), None);
        assert_eq!(stop(&[&[true][..], &bad].concat(), 0, None, None), Some(Stop::Failures));
        assert_eq!(stop(&[false, false, false, false, true], 0, None, None), None);
        assert_eq!(stop(&[], MOST_PER_DAY - 1, None, None), None);
        assert_eq!(stop(&[], MOST_PER_DAY, None, None), Some(Stop::Day));
        assert_eq!((stop(&[], 2, Some(3), None), stop(&[], 3, Some(3), None)), (None, Some(Stop::Day)));
        // A bundle from another program cannot raise the limit.
        assert_eq!(stop(&[], MOST_PER_DAY, Some(MOST_PER_DAY * 9), None), Some(Stop::Day));
        assert_eq!(stop(&[], 0, None, Some(MOST_DEPTH - 1)), None);
        assert_eq!(stop(&[], 0, None, Some(MOST_DEPTH)), Some(Stop::Depth));
    }

    #[test]
    fn each_wrong_part_is_named() {
        let tool = serde_json::json!({"lines": {"about": "x", "run": ["a"]}});
        let tools = serde_json::from_value(tool).unwrap();
        let shop = Key::parse("shop").unwrap();
        let problem = |on: &str, change: serde_json::Value| {
            let mut trigger = serde_json::json!({"on": on, "ask": "lines", "question": "What now?"});
            trigger[if on == "time" { "at" } else { "scope" }] =
                if on == "time" { "07:00" } else { "shop/prices" }.into();
            for (name, value) in change.as_object().unwrap() {
                trigger[name] = value.clone();
            }
            trigger_problem(&serde_json::from_value(trigger).unwrap(), &tools, Some(&shop))
        };
        for on in ["time", "changed", "approved"] {
            assert_eq!(problem(on, serde_json::json!({})), None);
            assert_eq!(problem(on, serde_json::json!({"per_day": 100})), None);
        }
        for (on, change, named) in [
            ("changed", serde_json::json!({"ask": "other"}), "`other`"),
            ("changed", serde_json::json!({"question": " "}), "`question`"),
            ("changed", serde_json::json!({"per_day": 0}), "`per_day`"),
            ("changed", serde_json::json!({"per_day": 101}), "`per_day`"),
            ("changed", serde_json::json!({"scope": null}), "`scope`"),
            ("changed", serde_json::json!({"scope": "team"}), "`team`"),
            ("changed", serde_json::json!({"scope": "sys/tasks"}), "`sys/`"),
            ("changed", serde_json::json!({"scope": "shop/plugins/sales/answers"}), "starts nothing"),
            ("approved", serde_json::json!({"at": "07:00"}), "`at`"),
            ("time", serde_json::json!({"at": null}), "`at`"),
            ("time", serde_json::json!({"at": "25:00"}), "`at`"),
            ("time", serde_json::json!({"scope": "shop"}), "`scope`"),
        ] {
            let found = problem(on, change).unwrap();
            assert!(found.contains(named), "{named}: {found}");
        }
    }
}
