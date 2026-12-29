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
    /// The places that a value has at most when it is added to those of other pages.
    pub const ADDED_PLACES: u32 = 18;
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

    /// The number as it is added to those of other pages, and whether that changed it. Fractions such as a third have no
    /// end, and thousands of them have no common one that any program could hold. So such a value gets
    /// [`Exact::ADDED_PLACES`] places first, and whoever shows the sum can say so.
    pub(super) fn to_add(self) -> Option<(Self, bool)> {
        if 10_i128.pow(Self::ADDED_PLACES) % self.parts == 0 {
            return Some((self, false));
        }
        self.round(Self::ADDED_PLACES).map(|round| (round, true))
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

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// A day, or a day with its time, as it stands in the page. The day is always the one that is written there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// Milliseconds since the start of 1970, by the clock that is written there. Of a day alone, its start.
    at: i64,
    has_time: bool,
    /// The minutes that the clock is ahead of UTC, if the page says it.
    zone: Option<i32>,
}

/// Why a moment cannot be moved.
pub(super) enum Unmoved {
    NotWhole,
    NoSuchDay,
}

impl Moment {
    /// `2026-02-06`, `2026-02-06 14:30`, and both ways to say the zone: `Z` and `+07:00`.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let (day, rest) = (text.get(..10)?, text.get(10..)?);
        let start = Timestamp::end_of_day(day, 0).ok()?.as_millis().div_euclid(DAY) * DAY;
        if rest.is_empty() {
            return Some(Self { at: start, has_time: false, zone: None });
        }
        let time = rest.strip_prefix([' ', 'T'])?;
        let (time, zone) = match time.find(['Z', '+', '-']) {
            Some(at) => (&time[..at], Some(zone(&time[at..])?)),
            None => (time, None),
        };
        let seconds = if time.len() == 5 { ":00" } else { "" };
        let is_plain = time.bytes().all(|sign| sign.is_ascii_digit() || matches!(sign, b':' | b'.'));
        let at: Timestamp = format!("{day}T{time}{seconds}Z").parse().ok()?;
        is_plain.then_some(Self { at: at.as_millis(), has_time: true, zone })
    }

    fn day_number(self) -> i64 {
        self.at.div_euclid(DAY)
    }

    /// Both as they can be compared. Beside a day without a time only the days count. `None` if only one says its zone:
    /// then nobody knows how far they are apart.
    fn beside(self, other: Self) -> Option<(i64, i64)> {
        if !self.has_time || !other.has_time {
            return Some((self.day_number() * DAY, other.day_number() * DAY));
        }
        match (self.zone, other.zone) {
            (None, None) => Some((self.at, other.at)),
            (Some(one), Some(two)) => {
                Some((self.at - i64::from(one) * MINUTE, other.at - i64::from(two) * MINUTE))
            }
            _ => None,
        }
    }

    pub(super) fn against(self, other: Self) -> Option<Ordering> {
        self.beside(other).map(|(one, two)| one.cmp(&two))
    }

    /// For the first or the last of many. A day alone comes before each time on it.
    pub(super) fn place(self, other: Self) -> Option<Ordering> {
        self.against(other).map(|order| order.then(self.has_time.cmp(&other.has_time)))
    }

    /// The days from the other one to this. The outer `None` says that only one of them has a zone.
    pub(super) fn days_since(self, other: Self) -> Option<Option<Exact>> {
        let (one, two) = self.beside(other)?;
        Some(Exact::of(i128::from(one) - i128::from(two), i128::from(DAY)))
    }

    pub(super) fn moved(self, days: Exact) -> Result<Self, Unmoved> {
        let step = Exact::of(DAY.into(), 1).and_then(|day| days.times(day)).ok_or(Unmoved::NoSuchDay)?;
        let is_whole = if self.has_time { step.parts == 1 } else { days.parts == 1 };
        if !is_whole {
            return Err(Unmoved::NotWhole);
        }
        let at = step.as_whole().and_then(|step| self.at.checked_add(step));
        let is_on_the_calendar =
            |at: &i64| Timestamp::from_millis(*at).is_ok_and(|at| !at.to_string().starts_with('-'));
        at.filter(is_on_the_calendar).map(|at| Self { at, ..self }).ok_or(Unmoved::NoSuchDay)
    }

    fn day_so_far(self, back: i64) -> String {
        let day = Timestamp::from_millis((self.day_number() - back) * DAY);
        day.map(crate::day_of).unwrap_or_default()
    }

    /// Its day, such as `2026-02-06`. These four are for groups, and their words stand in the order of time.
    #[must_use]
    pub fn day(&self) -> String {
        self.day_so_far(0)
    }

    /// The Monday of its week, such as `2026-02-02`.
    #[must_use]
    pub fn week(&self) -> String {
        // 1970 began on a Thursday.
        self.day_so_far((self.day_number() + 3).rem_euclid(7))
    }

    /// Its month, such as `2026-02`.
    #[must_use]
    pub fn month(&self) -> String {
        self.day().chars().take(7).collect()
    }

    /// Its year, such as `2026`.
    #[must_use]
    pub fn year(&self) -> String {
        self.day().chars().take(4).collect()
    }
}

/// The minutes of a zone such as `Z` or `+07:00`.
fn zone(text: &str) -> Option<i32> {
    if text == "Z" {
        return Some(0);
    }
    let (hours, minutes) = text.get(1..)?.split_once(':')?;
    let number = |text: &str, most: i32| -> Option<i32> {
        let is_right = text.len() == 2 && text.bytes().all(|sign| sign.is_ascii_digit());
        text.parse().ok().filter(|number| is_right && *number <= most)
    };
    let ahead = number(hours, 23)? * 60 + number(minutes, 59)?;
    Some(if text.starts_with('-') { -ahead } else { ahead })
}

/// As it stands in a page: `2026-02-06` or `2026-02-06 14:30`, with the zone if the page said one.
impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.day())?;
        if !self.has_time {
            return Ok(());
        }
        let shown = Timestamp::from_millis(self.at).map_err(|_| fmt::Error)?.to_string();
        let time = shown.split_once('T').map_or("", |(_, time)| time.trim_end_matches('Z'));
        write!(f, " {}", time.strip_suffix(":00").unwrap_or(time))?;
        match self.zone {
            None => Ok(()),
            Some(0) => f.write_str("Z"),
            Some(ahead) => {
                let sign = if ahead < 0 { '-' } else { '+' };
                write!(f, "{sign}{:02}:{:02}", ahead.abs() / 60, ahead.abs() % 60)
            }
        }
    }
}
