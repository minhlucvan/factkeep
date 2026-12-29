//! Numbers without rounding, and moments.

use std::cmp::Ordering;
use std::fmt;

use factkeep_contract::Timestamp;

use crate::numbers::Digits;

/// A number as a fraction of whole numbers, so that `1 / 3 * 3` is 1. Whatever would be too long for that gives `None`,
/// and never a number that is nearly right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exact {
    /// It has the sign.
    whole: i128,
    /// Above zero, and it has no divisor in common with `whole`.
    parts: i128,
}

impl Exact {
    /// The places that people see behind the point.
    pub const PLACES: u32 = 10;
    /// With this, the next digit can always be found.
    const MOST_PARTS: i128 = 10_i128.pow(36);

    pub(crate) fn of(whole: i128, parts: i128) -> Option<Self> {
        let (whole, parts) =
            if parts < 0 { (whole.checked_neg()?, parts.checked_neg()?) } else { (whole, parts) };
        if parts == 0 || whole == i128::MIN {
            return None;
        }
        let common = divisor(whole, parts);
        let (whole, parts) = (whole / common, parts / common);
        (parts <= Self::MOST_PARTS).then_some(Self { whole, parts })
    }

    pub(super) fn whole(number: usize) -> Option<Self> {
        Self::of(i128::try_from(number).ok()?, 1)
    }

    /// The number of a property, if it is one: then `None` within says that it is too long.
    pub(super) fn read(text: &str) -> Option<Option<Self>> {
        let digits = Digits::held(text)?.to_string();
        let (whole, part) = digits.split_once('.').unwrap_or((&digits, ""));
        let read = || {
            let parts = 10_i128.checked_pow(u32::try_from(part.len()).ok()?)?;
            Self::of(format!("{whole}{part}").parse().ok()?, parts)
        };
        Some(read())
    }

    pub(super) fn is_zero(self) -> bool {
        self.whole == 0
    }

    pub(super) fn minus(self) -> Self {
        // `i128::MIN` is never there.
        Self { whole: -self.whole, ..self }
    }

    pub(super) fn plus(self, other: Self) -> Option<Self> {
        let common = divisor(self.parts, other.parts);
        let (mine, others) = (other.parts / common, self.parts / common);
        let whole = self.whole.checked_mul(mine)?.checked_add(other.whole.checked_mul(others)?)?;
        Self::of(whole, self.parts.checked_mul(mine)?)
    }

    pub(super) fn times(self, other: Self) -> Option<Self> {
        let (one, two) = (divisor(self.whole, other.parts), divisor(other.whole, self.parts));
        let whole = (self.whole / one).checked_mul(other.whole / two)?;
        Self::of(whole, (self.parts / two).checked_mul(other.parts / one)?)
    }

    /// `None` also if `other` is 0.
    pub(super) fn over(self, other: Self) -> Option<Self> {
        self.times(Self::of(other.parts, other.whole)?)
    }

    /// The whole part and so many places behind the point, both without a sign, and whether something was left out.
    fn places(self, places: u32) -> (i128, i128, bool) {
        let size = self.whole.abs();
        let (mut whole, mut rest, mut part) = (size / self.parts, size % self.parts, 0);
        for _ in 0..places {
            rest *= 10;
            part = part * 10 + rest / self.parts;
            rest %= self.parts;
        }
        // At a half it goes away from zero, as on an invoice.
        if rest * 2 >= self.parts {
            part += 1;
        }
        if part == 10_i128.pow(places) {
            (whole, part) = (whole + 1, 0);
        }
        (whole, part, rest != 0)
    }

    pub(super) fn round(self, places: u32) -> Option<Self> {
        let (whole, part, _) = self.places(places);
        let parts = 10_i128.pow(places);
        let size = Self::of(whole.checked_mul(parts)?.checked_add(part)?, parts)?;
        Some(if self.whole < 0 { size.minus() } else { size })
    }

    /// Whether people see a little less than there is, such as `0.3333333333` for a third. Programs reckon with all of it.
    #[must_use]
    pub fn is_rounded_when_shown(&self) -> bool {
        self.places(Self::PLACES).2
    }

    /// The number, if it is whole.
    pub(super) fn as_whole(self) -> Option<i64> {
        (self.parts == 1).then(|| i64::try_from(self.whole).ok()).flatten()
    }
}

fn divisor(one: i128, two: i128) -> i128 {
    let (mut one, mut two) = (one.abs(), two.abs());
    while two != 0 {
        (one, two) = (two, one % two);
    }
    one.max(1)
}

impl Ord for Exact {
    /// Two fractions digit by digit, so that no product can be too long.
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut one, mut two) = ((self.whole, self.parts), (other.whole, other.parts));
        loop {
            let wholes = one.0.div_euclid(one.1).cmp(&two.0.div_euclid(two.1));
            let rests = (one.0.rem_euclid(one.1), two.0.rem_euclid(two.1));
            if wholes != Ordering::Equal || rests.0 == 0 || rests.1 == 0 {
                return wholes.then(rests.0.cmp(&rests.1));
            }
            // Of what is left, the larger one has the smaller reverse.
            (one, two) = ((two.1, rests.1), (one.1, rests.0));
        }
    }
}

impl PartialOrd for Exact {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// As YAML writes it, with at most [`Exact::PLACES`] places.
impl fmt::Display for Exact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, part, _) = self.places(Self::PLACES);
        let sign = if self.whole < 0 && (whole, part) != (0, 0) { "-" } else { "" };
        let places = Self::PLACES as usize;
        let shown = format!("{sign}{whole}.{part:0places$}");
        f.write_str(shown.trim_end_matches('0').trim_end_matches('.'))
    }
}

const DAY: i64 = 24 * 60 * 60_000;

/// A day, or a day with its time as it stands in the page. Nobody says there in which part of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// Milliseconds since the start of 1970. Of a day alone, its start.
    at: i64,
    has_time: bool,
}

/// Why a moment cannot be moved.
pub(super) enum Unmoved {
    NotWhole,
    NoSuchDay,
}

impl Moment {
    pub(super) fn read(text: &str) -> Option<Self> {
        let (day, rest) = (text.get(..10)?, text.get(10..)?);
        let start = Timestamp::end_of_day(day, 0).ok()?.as_millis().div_euclid(DAY) * DAY;
        if rest.is_empty() {
            return Some(Self { at: start, has_time: false });
        }
        let time = rest.strip_prefix([' ', 'T'])?;
        let seconds = if time.len() == 5 { ":00" } else { "" };
        let is_plain = time.bytes().all(|sign| sign.is_ascii_digit() || matches!(sign, b':' | b'.'));
        let at: Timestamp = format!("{day}T{time}{seconds}Z").parse().ok()?;
        is_plain.then_some(Self { at: at.as_millis(), has_time: true })
    }

    /// For the first or the last of many. A day alone counts from its start.
    pub(super) fn place(self) -> i64 {
        self.at
    }

    /// Beside a day without a time only the days count.
    fn beside(self, other: Self) -> (i64, i64) {
        let day = |one: Self| one.at.div_euclid(DAY) * DAY;
        if self.has_time && other.has_time { (self.at, other.at) } else { (day(self), day(other)) }
    }

    pub(super) fn against(self, other: Self) -> Ordering {
        let (one, two) = self.beside(other);
        one.cmp(&two)
    }

    /// The days from the other one to this.
    pub(super) fn days_since(self, other: Self) -> Option<Exact> {
        let (one, two) = self.beside(other);
        Exact::of(i128::from(one) - i128::from(two), i128::from(DAY))
    }

    pub(super) fn moved(self, days: Exact) -> Result<Self, Unmoved> {
        let step = Exact::of(DAY.into(), 1).and_then(|day| days.times(day)).ok_or(Unmoved::NoSuchDay)?;
        let is_whole = if self.has_time { step.parts == 1 } else { days.parts == 1 };
        if !is_whole {
            return Err(Unmoved::NotWhole);
        }
        let at = step.as_whole().and_then(|step| self.at.checked_add(step));
        let at = at.filter(|at| Timestamp::from_millis(*at).is_ok_and(|at| !at.to_string().starts_with('-')));
        at.map(|at| Self { at, ..self }).ok_or(Unmoved::NoSuchDay)
    }
}

/// As it stands in a page: `2026-02-06` or `2026-02-06 14:30`.
impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = Timestamp::from_millis(self.at).map_err(|_| fmt::Error)?.to_string();
        let (day, time) = shown.split_once('T').unwrap_or((&shown, ""));
        if !self.has_time {
            return f.write_str(day);
        }
        let time = time.trim_end_matches('Z');
        write!(f, "{day} {}", time.strip_suffix(":00").unwrap_or(time))
    }
}
