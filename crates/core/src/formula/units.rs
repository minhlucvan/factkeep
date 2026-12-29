//! Units, as far as they can be multiplied and compared. Nothing is ever converted.

use std::collections::BTreeMap;

/// Each unit with how often it is multiplied: `EUR/h` is EUR once and h minus once. Without any it is a plain number.
/// `None` is a number that stands in the formula, and takes the unit of whatever is beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Unit(Option<BTreeMap<String, i32>>);

impl Unit {
    pub const ANY: Self = Self(None);

    pub fn read(words: Option<&str>) -> Self {
        let mut all = BTreeMap::new();
        for (at, side) in words.unwrap_or_default().split('/').enumerate() {
            for one in side.split(['·', '*']).map(str::trim).filter(|one| !matches!(*one, "" | "1")) {
                let (word, times) = match (one.strip_suffix('²'), one.strip_suffix('³')) {
                    (Some(word), _) => (word, 2),
                    (_, Some(word)) => (word, 3),
                    _ => (one, 1),
                };
                // Three units come from the formula itself, so their other names are the same.
                let word = match word {
                    "d" | "day" => "days",
                    "hour" | "hours" => "h",
                    "minute" | "minutes" => "min",
                    word => word,
                };
                *all.entry(word.to_owned()).or_insert(0) += if at == 0 { times } else { -times };
            }
        }
        all.retain(|_, times| *times != 0);
        Self(Some(all))
    }

    pub fn is_any(&self) -> bool {
        self.0.is_none()
    }

    pub fn is_none(&self) -> bool {
        self.0.as_ref().is_some_and(BTreeMap::is_empty)
    }

    /// The unit of both, or their names if they are two.
    pub fn both(&self, other: &Self) -> Result<Self, (String, String)> {
        match (&self.0, &other.0) {
            (None, _) => Ok(other.clone()),
            (_, None) => Ok(self.clone()),
            (Some(one), Some(two)) if one == two => Ok(self.clone()),
            _ => Err((self.called(), other.called())),
        }
    }

    fn is_percent(&self) -> bool {
        self.0.as_ref().is_some_and(|all| all.len() == 1 && all.get("%") == Some(&1))
    }

    /// Whether a number in this unit can stand where the other is wanted. A part of something, such as EUR by EUR, can be
    /// given in percent, and nothing else is ever another unit.
    pub fn suits(&self, wanted: &Self) -> bool {
        self.is_any() || self == wanted || (self.is_none() && wanted.is_percent())
    }

    /// A percent is a part of something, and that something keeps its unit.
    pub fn without_percent(&self) -> Self {
        let mut all = self.0.clone();
        if let Some(all) = &mut all {
            all.remove("%");
        }
        Self(all)
    }

    /// Multiplied, or divided if `times` is -1.
    pub fn with(&self, other: &Self, times: i32) -> Self {
        let (one, two) = match (&self.0, &other.0) {
            (None, None) => return Self::ANY,
            // Twice 5 % is 10 %.
            (Some(_), None) => return self.clone(),
            (None, Some(_)) if times == 1 => return other.clone(),
            _ => (self.without_percent(), other.without_percent()),
        };
        let mut all = one.0.unwrap_or_default();
        for (word, many) in two.0.unwrap_or_default() {
            // The length of a formula keeps this small.
            *all.entry(word).or_insert(0) += many * times;
        }
        all.retain(|_, times| *times != 0);
        Self(Some(all))
    }

    /// As people write it, such as `EUR/h`. Nothing if there is none.
    pub fn shown(&self) -> Option<String> {
        let all = self.0.as_ref().filter(|all| !all.is_empty())?;
        let side = |is_above: bool| {
            let side = all.iter().filter(|(_, times)| (**times > 0) == is_above);
            let words = side.map(|(word, times)| match times.abs() {
                1 => word.clone(),
                2 => format!("{word}²"),
                3 => format!("{word}³"),
                times => vec![word.as_str(); times.unsigned_abs() as usize].join("·"),
            });
            words.collect::<Vec<_>>()
        };
        let above = side(true).join("·");
        let above = if above.is_empty() { "1".to_owned() } else { above };
        Some(std::iter::once(above).chain(side(false)).collect::<Vec<_>>().join("/"))
    }

    /// Its name in a sentence.
    pub fn called(&self) -> String {
        self.shown().unwrap_or_else(|| "no unit".into())
    }
}
