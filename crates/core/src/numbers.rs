//! Numbers as people write them: read in every way that is possible, compared digit by digit, and written anew in the
//! same way.

use std::cmp::Ordering;

/// A number by its digits. A floating number would call two long ones the same that differ at the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Digits {
    negative: bool,
    /// Without zeros in front, so nothing for 0.
    whole: String,
    /// Without zeros behind.
    part: String,
}

impl Digits {
    fn new(negative: bool, whole: &str, part: &str) -> Self {
        let whole = whole.trim_start_matches('0').to_owned();
        let part = part.trim_end_matches('0').to_owned();
        Self { negative: negative && !(whole.is_empty() && part.is_empty()), whole, part }
    }

    /// The number of a property, where only a point can begin the part behind it, as in every YAML file.
    pub(crate) fn held(value: &str) -> Option<Self> {
        let (negative, digits) = signed(value);
        let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
        // `120.` and `.5` are numbers too, and `.` is none.
        let are_digits = |text: &str| text.bytes().all(|sign| sign.is_ascii_digit());
        (are_digits(whole) && are_digits(part) && !(whole.is_empty() && part.is_empty()))
            .then(|| Self::new(negative, whole, part))
    }
}

/// As YAML writes it, such as `1.5`.
impl std::fmt::Display for Digits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let whole = if self.whole.is_empty() { "0" } else { &self.whole };
        write!(f, "{}{whole}", if self.negative { "-" } else { "" })?;
        if self.part.is_empty() { Ok(()) } else { write!(f, ".{}", self.part) }
    }
}

impl Ord for Digits {
    fn cmp(&self, other: &Self) -> Ordering {
        let size = |one: &Self, two: &Self| {
            let whole = one.whole.len().cmp(&two.whole.len()).then_with(|| one.whole.cmp(&two.whole));
            whole.then_with(|| one.part.cmp(&two.part))
        };
        match (self.negative, other.negative) {
            (false, false) => size(self, other),
            (true, true) => size(other, self),
            (one, two) => two.cmp(&one),
        }
    }
}

impl PartialOrd for Digits {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn are_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|sign| sign.is_ascii_digit())
}

fn signed(text: &str) -> (bool, &str) {
    text.strip_prefix('-')
        .map_or_else(|| (false, text.strip_prefix('+').unwrap_or(text)), |rest| (true, rest))
}

/// One way to write a number: the sign before its part, if it has one, and the sign between groups of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Writing {
    point: Option<char>,
    group: Option<char>,
}

/// The spaces that people and programs put between groups.
const SPACES: [char; 3] = [' ', '\u{a0}', '\u{202f}'];

/// Every way to read these words as a number. `1.500` has two, and `about 5` has none.
fn readings(words: &str) -> Vec<(Writing, Digits)> {
    let (negative, digits) = signed(words);
    let read = |point: char, group: Option<char>| {
        let (whole, part) =
            digits.split_once(point).map_or((digits, None), |(whole, part)| (whole, Some(part)));
        // Without a part and without groups all ways are one.
        if !part.is_none_or(are_digits) || (group.is_none() && part.is_none() && point == ',') {
            return None;
        }
        let whole = match group {
            None => are_digits(whole).then(|| whole.to_owned())?,
            Some(group) => {
                let mut groups = whole.split(group);
                // Nobody writes 125 as `0.125`.
                let is_first =
                    |first: &&str| are_digits(first) && first.len() <= 3 && !first.starts_with('0');
                let first = groups.next().filter(is_first)?;
                let mut rest = groups.peekable();
                rest.peek()?;
                rest.try_fold(first.to_owned(), |all, next| {
                    (next.len() == 3 && are_digits(next)).then(|| all + next)
                })?
            }
        };
        let writing = Writing { point: part.map(|_| point), group };
        Some((writing, Digits::new(negative, &whole, part.unwrap_or_default())))
    };
    let mut ways = vec![('.', None), (',', None), ('.', Some(',')), (',', Some('.')), ('.', Some('\''))];
    // A space tells nothing about the point, so a number with spaces and no part is read once.
    let points: &[char] = if digits.contains(',') { &[','] } else { &['.'] };
    ways.extend(SPACES.iter().flat_map(|space| points.iter().map(|point| (*point, Some(*space)))));
    ways.into_iter().filter_map(|(point, group)| read(point, group)).collect()
}

/// Whether these words say the number of a property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// They do, in one of the ways to read them.
    Agrees,
    /// No way to read them gives it.
    Differs,
    /// They cannot be read for sure, so nobody says that they are wrong.
    Unsure,
}

/// Compares the words with the value of the property, both without a unit.
pub(crate) fn judged(words: &str, value: &str) -> Judged {
    let (ways, held) = (readings(words), Digits::held(value));
    let Some(held) = held else { return Judged::Unsure };
    if ways.is_empty() {
        Judged::Unsure
    } else if ways.iter().any(|(_, number)| *number == held) {
        Judged::Agrees
    } else {
        Judged::Differs
    }
}

/// Whether the words can be read as a number at all.
pub(crate) fn is_number(words: &str) -> bool {
    !readings(words).is_empty()
}

/// The one number that these words can be, as a property would hold it. `None` if they are none, or could be two.
pub(crate) fn only_reading(words: &str) -> Option<String> {
    let ways = readings(words);
    let (writing, first) = ways.first()?;
    let plain = words.chars().filter(|sign| Some(*sign) != writing.group);
    let plain = plain.map(|sign| if Some(sign) == writing.point { '.' } else { sign }).collect();
    ways.iter().all(|(_, other)| other == first).then_some(plain)
}

/// The words without the unit before or behind them, if a number is left.
pub(crate) fn without_unit<'a>(words: &'a str, unit: &str) -> Option<&'a str> {
    let unit = Some(unit.trim()).filter(|unit| !unit.is_empty())?;
    let rest = [words.strip_suffix(unit), words.strip_prefix(unit)];
    rest.into_iter().flatten().map(str::trim).find(|rest| is_number(rest))
}

/// How a property is read whose value people may read in another way too: `1.500` is 1.5 and no 1500.
pub(crate) fn read_as(value: &str) -> Option<String> {
    let held = Digits::held(value)?;
    readings(value).iter().any(|(_, other)| *other != held).then(|| held.to_string())
}

/// The new value in the writing of these words, which said the old one. `None` if nobody can know how: 40 becomes 40.5,
/// and the words do not tell whether that is a point or a comma.
pub(crate) fn rewritten(words: &str, old: &str, new: &str) -> Option<String> {
    let (was, number) = (Digits::held(old)?, Digits::held(new)?);
    // Two ways to read the same words never give one number.
    let (Writing { point, group }, _) = readings(words).into_iter().find(|(_, found)| *found == was)?;
    let places = point.map_or(0, |point| words.rsplit(point).next().unwrap_or_default().len());
    let (whole, part) = signed(new).1.split_once('.').unwrap_or((signed(new).1, ""));
    // `1.5` said 1.50, so it says 1.8 when that becomes 1.80.
    let mut part = part.to_owned();
    while part.len() > places && part.ends_with('0') {
        part.pop();
    }
    // Three places alone look like a group, so none are added to make three.
    while part.len() < places && (places != 3 || group.is_some()) {
        part.push('0');
    }
    let point = match (part.is_empty(), point, group) {
        (true, ..) => None,
        (_, Some(point), _) => Some(point),
        (_, None, Some(',')) => Some('.'),
        (_, None, Some('.')) => Some(','),
        (_, None, _) => return None,
    };
    let mut made = if number.negative { "-".to_owned() } else { String::new() };
    for (at, digit) in whole.chars().enumerate() {
        if at > 0 && (whole.len() - at) % 3 == 0 {
            made.extend(group);
        }
        made.push(digit);
    }
    made.extend(point);
    made.push_str(&part);
    // Whatever was overlooked above, no words are written that say another number.
    (judged(&made, new) == Judged::Agrees).then_some(made)
}

#[cfg(test)]
mod tests;
