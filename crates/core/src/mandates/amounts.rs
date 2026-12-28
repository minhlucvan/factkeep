//! Amounts, such as `4`, `"4.05 EUR"` or `{"price": 4, "currency": "EUR"}`, compared without rounding.

use factkeep_contract::Value;

use crate::numbers::only_reading;

/// A number without rounding: `whole` divided by ten so many times.
#[derive(Clone, Copy, Debug)]
struct Exact {
    whole: i128,
    places: u32,
}

impl Exact {
    /// `None` if it is written with an exponent, or is longer than anybody can compute with here.
    fn read(text: &str) -> Option<Self> {
        let (whole, part) = text.split_once('.').unwrap_or((text, ""));
        let whole = format!("{}{part}", whole.strip_prefix('+').unwrap_or(whole)).parse().ok()?;
        Some(Self { whole, places: u32::try_from(part.len()).ok()? })
    }

    fn at(self, places: u32) -> Option<i128> {
        self.whole.checked_mul(10_i128.checked_pow(places.checked_sub(self.places)?)?)
    }
}

/// A number with what stands around it.
#[derive(Clone, Debug)]
pub(super) struct Amount {
    exact: Exact,
    /// As a person wrote it.
    pub shown: String,
    /// The unit, or all other fields.
    unit: Value,
}

/// How far apart two amounts are.
pub(super) enum Apart {
    /// At most so far as is allowed.
    Within(String),
    /// Further.
    Beyond(String),
    /// Nobody can tell, and this is why.
    Unknown(String),
}

impl Amount {
    /// The one amount in this value, or why there is none.
    pub fn read(value: &Value) -> Result<Self, String> {
        let odd = || format!("`{}` holds no number that can be read in only one way", short(value));
        let made = |number: String, unit: Value| {
            let exact = Exact::read(&number).ok_or_else(odd)?;
            Ok(Self { exact, shown: short(value), unit })
        };
        match value {
            Value::Number(number) => made(number.to_string(), Value::Null),
            Value::String(words) => {
                let is_part = |sign: char| sign.is_ascii_digit() || matches!(sign, '-' | '+');
                let start = words.find(is_part).ok_or_else(odd)?;
                let end = words.rfind(|sign: char| sign.is_ascii_digit()).ok_or_else(odd)? + 1;
                let number = words.get(start..end).and_then(only_reading).ok_or_else(odd)?;
                let around = [&words[..start], &words[end..]].map(str::trim);
                let unit = if around == ["", ""] { Value::Null } else { around.to_vec().into() };
                made(number, unit)
            }
            Value::Object(fields) => {
                let mut numbers = fields.iter().filter(|(_, held)| held.is_number());
                let (Some((name, number)), None) = (numbers.next(), numbers.next()) else {
                    return Err(odd());
                };
                let mut rest = fields.clone();
                rest.remove(name);
                // The name of the number belongs to it too: a price is no weight.
                made(number.to_string(), Value::Array(vec![name.clone().into(), rest.into()]))
            }
            _ => Err(odd()),
        }
    }

    pub fn has_the_unit_of(&self, other: &Self) -> bool {
        self.unit == other.unit
    }

    /// Whether this is at most so many percent of `from` away from it.
    pub fn apart(&self, from: &Self, percent: &str) -> Apart {
        let long = || Apart::Unknown("these numbers are too long to compare".into());
        let Some(limit) = Exact::read(percent) else { return long() };
        let places = self.exact.places.max(from.exact.places);
        let (Some(new), Some(old)) = (self.exact.at(places), from.exact.at(places)) else { return long() };
        let Some(moved) = new.checked_sub(old).and_then(i128::checked_abs) else { return long() };
        if moved == 0 {
            return Apart::Within("0 percent".into());
        }
        if old == 0 {
            return Apart::Unknown("nothing is a percent of 0".into());
        }
        let sides = || {
            let one = moved.checked_mul(100)?.checked_mul(10_i128.checked_pow(limit.places)?)?;
            Some((one, limit.whole.checked_mul(old.checked_abs()?)?))
        };
        let (Some((is, may)), Some(hundredths)) =
            (sides(), moved.checked_mul(10_000).zip(old.checked_abs()).map(|(moved, old)| moved / old))
        else {
            return long();
        };
        let shown = format!("{}.{:02}", hundredths / 100, hundredths % 100);
        let shown = format!("{} percent", shown.trim_end_matches('0').trim_end_matches('.'));
        if is <= may { Apart::Within(shown) } else { Apart::Beyond(shown) }
    }
}

/// A value in a few words, for a reason.
pub(super) fn short(value: &Value) -> String {
    const MOST: usize = 80;
    let whole = value.as_str().map_or_else(|| value.to_string(), str::to_owned);
    let mut signs = whole.chars();
    let start: String = signs.by_ref().take(MOST).collect();
    if signs.next().is_some() { format!("{start}…") } else { whole }
}
