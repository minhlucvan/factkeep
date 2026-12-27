use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use jiff::civil::Date;
use jiff::tz::Offset;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

/// A moment in UTC, to the millisecond. As text it is RFC 3339, such as `2026-12-25T09:30:00Z`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Timestamp(i64);

/// Where a store reads the time. Tests pass one they control.
pub type Clock = Arc<dyn Fn() -> Timestamp + Send + Sync>;

/// Why a text or a number is not a moment.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a date: use 2026-12-25 or 2026-12-25T09:30:00Z, between the years 0 and 9999")]
pub struct InvalidTime(String);

impl Timestamp {
    /// The moment this many milliseconds after the start of 1970.
    pub fn from_millis(millis: i64) -> Result<Self, InvalidTime> {
        let invalid = || InvalidTime(millis.to_string());
        let moment = jiff::Timestamp::from_millisecond(millis).map_err(|_| invalid())?;
        let year = Offset::UTC.to_datetime(moment).year();
        if (0..=9999).contains(&year) { Ok(Self(millis)) } else { Err(invalid()) }
    }

    /// Milliseconds since the start of 1970.
    pub fn as_millis(self) -> i64 {
        self.0
    }

    /// The last moment of a day such as `2026-12-25`, for a place this many minutes ahead of UTC.
    ///
    /// A fact dated only by day may have come at any hour, so it counts from the day's end.
    pub fn end_of_day(day: &str, minutes_ahead: i32) -> Result<Self, InvalidTime> {
        let invalid = || InvalidTime(day.to_owned());
        if day.len() != 10 {
            return Err(invalid());
        }
        let date: Date = day.parse().map_err(|_| invalid())?;
        let offset = minutes_ahead.checked_mul(60).and_then(|seconds| Offset::from_seconds(seconds).ok());
        let last = offset.ok_or_else(invalid)?.to_timestamp(date.at(23, 59, 59, 999_000_000));
        Self::from_millis(last.map_err(|_| invalid())?.as_millisecond()).map_err(|_| invalid())
    }
}

/// By hand, because serde reads it from a text and would say no more than that.
impl JsonSchema for Timestamp {
    fn schema_name() -> Cow<'static, str> {
        "Timestamp".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "format": "date-time",
            "description": "A moment in UTC, to the millisecond, such as `2026-12-25T09:30:00Z`.",
        })
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        jiff::Timestamp::from_millisecond(self.0).map_err(|_| fmt::Error)?.fmt(f)
    }
}

impl FromStr for Timestamp {
    type Err = InvalidTime;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid = || InvalidTime(text.to_owned());
        let moment: jiff::Timestamp = text.parse().map_err(|_| invalid())?;
        // Rounding up means a fact can appear late, never early.
        let up = i64::from(moment.subsec_nanosecond().rem_euclid(1_000_000) != 0);
        let floor = moment.as_nanosecond().div_euclid(1_000_000);
        Self::from_millis(i64::try_from(floor).map_err(|_| invalid())? + up).map_err(|_| invalid())
    }
}

impl TryFrom<String> for Timestamp {
    type Error = InvalidTime;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Timestamp> for String {
    fn from(moment: Timestamp) -> Self {
        moment.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_moments_agree() {
        for text in ["2026-12-25T09:30:00Z", "1969-12-31T23:59:59.999Z", "0000-01-01T00:00:00Z"] {
            assert_eq!(text.parse::<Timestamp>().unwrap().to_string(), text);
        }
        let hanoi: Timestamp = "2026-12-25T09:30:00+07:00".parse().unwrap();
        assert_eq!(hanoi.to_string(), "2026-12-25T02:30:00Z");
        assert_eq!("1969-12-31T23:59:59.9991Z".parse::<Timestamp>().unwrap().as_millis(), 0);
        for bad in ["", "yesterday", "2026-12-25", "2026-02-30T00:00:00Z", "2026-12-25T09:30:00"] {
            assert!(bad.parse::<Timestamp>().is_err(), "{bad:?} was accepted");
        }
        assert!(Timestamp::from_millis(i64::MAX).is_err());
    }

    #[test]
    fn a_day_counts_from_its_end() {
        assert_eq!(Timestamp::end_of_day("2026-12-25", 0).unwrap().to_string(), "2026-12-25T23:59:59.999Z");
        assert_eq!(Timestamp::end_of_day("2026-12-25", 420).unwrap().to_string(), "2026-12-25T16:59:59.999Z");
        for bad in ["2026-02-29", "2026-12-25T00:00:00Z", "25/12/2026", ""] {
            assert!(Timestamp::end_of_day(bad, 0).is_err(), "{bad:?} was accepted");
        }
        assert!(Timestamp::end_of_day("2026-12-25", i32::MAX).is_err());
    }
}
