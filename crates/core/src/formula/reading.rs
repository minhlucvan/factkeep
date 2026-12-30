//! From the words of a formula to what it says. Whatever is wrong with it is said here, before it is stored.

use std::collections::BTreeSet;
use std::ops::Range;

use factkeep_contract::{FieldKind, Property};

use super::exact::{Exact, Moment};
use super::units::Unit;
use crate::plain::short;

/// The most values of a formula. A name counts once, so a formula that was taken is never too long with other names.
const MOST_VALUES: usize = 500;
/// The most signs, whatever they say.
const LONGEST: usize = 100_000;
/// How deep brackets, `if`, `not` and a minus may stand in each other.
const DEEPEST: usize = 60;
const KEPT: [&str; 8] = ["if", "then", "else", "and", "or", "not", "yes", "no"];
const KNOWN: &str = "it knows + - * / ( ) = != < <= > >= and the words and, or, not, if, then, else, round, min, max, empty, hours, minutes";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Said {
    Number(Exact),
    Day(Moment),
    Words(String),
    YesNo(bool),
    /// The id of a property.
    Property(String),
    /// Whether this property has nothing.
    Empty(String),
    Minus(Box<Said>),
    Not(Box<Said>),
    Two(Box<Said>, Sign, Box<Said>),
    If(Box<[Said; 3]>),
    Round(Box<Said>, u32),
    /// The smallest of these, or the largest.
    One(Vec<Said>, bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    Plus,
    Minus,
    Times,
    Over,
    Is,
    IsNot,
    Less,
    AtMost,
    More,
    AtLeast,
    And,
    Or,
}

/// What a part of a formula gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Gives {
    Number(Unit),
    Day {
        has_time: bool,
    },
    /// Words, and the id of the property if they are its choices.
    Words(Option<String>),
    YesNo,
    People,
    /// The name of a property that nothing but `empty` can be asked of, and why.
    Nothing(String),
}

impl Gives {
    pub fn kind(&self) -> Option<FieldKind> {
        Some(match self {
            Self::Number(_) => FieldKind::Number,
            Self::Day { has_time: false } => FieldKind::Date,
            Self::Day { has_time: true } => FieldKind::DateTime,
            Self::Words(_) => FieldKind::Words,
            Self::YesNo => FieldKind::Check,
            Self::People | Self::Nothing(_) => return None,
        })
    }

    pub fn word(&self) -> &'static str {
        match self {
            Self::Number(_) => "a number",
            Self::Day { .. } => "a day",
            Self::Words(_) => "words",
            Self::YesNo => "yes or no",
            Self::People => "people",
            Self::Nothing(_) => "nothing to reckon with",
        }
    }
}

/// What the values of a property are here. The words of its choices are its kind if nobody said one.
pub(super) fn kind_of(property: &Property) -> Option<FieldKind> {
    let has_choices = property.choices.iter().any(|one| !one.removed);
    property.kind.or_else(|| has_choices.then_some(FieldKind::Choice))
}

fn of_property(property: &Property) -> Gives {
    let name = short(property.called());
    match kind_of(property) {
        Some(FieldKind::Number) => Gives::Number(Unit::read(property.unit.as_deref())),
        Some(FieldKind::Date) => Gives::Day { has_time: false },
        Some(FieldKind::DateTime) => Gives::Day { has_time: true },
        Some(FieldKind::Words) => Gives::Words(None),
        Some(FieldKind::Choice | FieldKind::Status) => Gives::Words(Some(property.id.clone())),
        Some(FieldKind::Check) => Gives::YesNo,
        Some(FieldKind::Who) => Gives::People,
        Some(FieldKind::Page) => Gives::Nothing(format!("{name} is a page")),
        Some(FieldKind::Many) => Gives::Nothing(format!("{name} can be several choices")),
        Some(FieldKind::File) => Gives::Nothing(format!("{name} is a file")),
        None => Gives::Nothing(format!("say first what {name} holds: nobody chose its kind")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    /// A run of letters and digits.
    Word,
    Day,
    Quoted,
    /// A name in square brackets.
    Name,
    /// An id in braces.
    Id,
    Sign,
}

fn tokens(text: &str) -> Result<Vec<(Token, Range<usize>)>, String> {
    let mut found = Vec::new();
    let mut at = 0;
    let is_word = |sign: char| sign.is_alphanumeric() || sign == '_';
    while let Some(sign) = text[at..].chars().next() {
        let rest = &text[at..];
        let closed = |by: char, name: &str| {
            let end = rest[1..].find(by).map(|end| end + 2);
            end.ok_or_else(|| format!("{name} begins here and never ends: “{}”", short(rest)))
        };
        let (token, long) = match sign {
            sign if sign.is_whitespace() => {
                at += sign.len_utf8();
                continue;
            }
            '"' => (Token::Quoted, closed('"', "a quotation")?),
            '[' => (Token::Name, closed(']', "a name without its closing ]")?),
            '{' => (Token::Id, closed('}', "an id without its closing }")?),
            sign if is_word(sign) => {
                let is_day = rest.get(..10).is_some_and(looks_like_a_day)
                    && !rest[10..].chars().next().is_some_and(is_word);
                if is_day {
                    (Token::Day, 10)
                } else {
                    let mut long = 0;
                    for (place, one) in rest.char_indices() {
                        // The point belongs to a number, and to nothing else.
                        let has_digits = |text: &str| text.bytes().all(|sign| sign.is_ascii_digit());
                        let is_point = one == '.'
                            && has_digits(&rest[..place])
                            && rest[place + 1..].starts_with(|next: char| next.is_ascii_digit());
                        if !is_word(one) && !is_point {
                            break;
                        }
                        long = place + one.len_utf8();
                    }
                    (Token::Word, long)
                }
            }
            '<' | '>' | '!' if rest[1..].starts_with('=') => (Token::Sign, 2),
            '+' | '-' | '*' | '/' | '(' | ')' | ',' | '=' | '<' | '>' => (Token::Sign, 1),
            sign => return Err(format!("no formula knows the sign “{sign}”: {KNOWN}")),
        };
        found.push((token, at..at + long));
        at += long;
    }
    Ok(found)
}

fn looks_like_a_day(text: &str) -> bool {
    let is_right =
        |(at, sign): (usize, u8)| if matches!(at, 4 | 7) { sign == b'-' } else { sign.is_ascii_digit() };
    text.bytes().enumerate().all(is_right)
}

/// What a formula says, what it gives, and where it names which property.
pub(super) type Read = (Said, Gives, Vec<(Range<usize>, String)>);

/// Why a formula was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unread {
    /// It names this property, by its id, and nobody knows yet what that gives.
    Waits(String),
    /// It cannot be.
    Wrong(String),
}

/// Reads a formula. `open` has the worked-out properties of which nobody knows yet what they give.
pub(super) fn read(text: &str, properties: &[Property], open: &BTreeSet<String>) -> Result<Read, Unread> {
    let wrong = |why: String| Err(Unread::Wrong(why));
    if text.chars().count() > LONGEST {
        return wrong(format!("a formula has at most {LONGEST} signs"));
    }
    let tokens = tokens(text).map_err(Unread::Wrong)?;
    if tokens.is_empty() {
        return wrong("the formula is empty".into());
    }
    let mut reader =
        Reader { text, tokens, at: 0, deep: 0, values: 0, properties, named: Vec::new(), open, waits: None };
    let read = reader.any();
    if let Some(id) = reader.waits.take() {
        return Err(Unread::Waits(id));
    }
    let (said, gives) = read.map_err(Unread::Wrong)?;
    if let Some(rest) = reader.next_words() {
        let help = if rest == ")" { "there is no bracket before it" } else { "a sign is missing before it" };
        return wrong(format!("“{}” cannot stand there: {help}", short(rest)));
    }
    match &gives {
        Gives::Nothing(why) => wrong(format!("a formula cannot give this: {why}")),
        Gives::People => {
            wrong(format!("{} names people, and a formula cannot give them", short(text.trim())))
        }
        _ => Ok((said, gives, reader.named)),
    }
}

/// The ids that a stored formula names.
pub(crate) fn ids_in(text: &str) -> Vec<String> {
    let ids = tokens(text).unwrap_or_default().into_iter().filter(|(token, _)| *token == Token::Id);
    ids.map(|(_, place)| text[place.start + 1..place.end - 1].trim().to_owned()).collect()
}

/// Whether a name can stand in a formula without square brackets.
pub(super) fn is_plain_name(name: &str) -> bool {
    let is_word = |word: &str| {
        !word.is_empty()
            && !KEPT.contains(&word)
            && word.chars().all(|sign| sign.is_alphanumeric() || sign == '_')
    };
    !name.starts_with(|sign: char| sign.is_ascii_digit()) && name.split(' ').all(is_word)
}

struct Reader<'a> {
    text: &'a str,
    tokens: Vec<(Token, Range<usize>)>,
    at: usize,
    deep: usize,
    values: usize,
    properties: &'a [Property],
    named: Vec<(Range<usize>, String)>,
    open: &'a BTreeSet<String>,
    waits: Option<String>,
}

type Part = Result<(Said, Gives), String>;

impl<'a> Reader<'a> {
    fn next_words(&self) -> Option<&'a str> {
        self.tokens.get(self.at).map(|(_, place)| &self.text[place.clone()])
    }

    /// Goes on if this sign or word is next.
    fn takes(&mut self, wanted: &str) -> bool {
        let is_it =
            self.tokens.get(self.at).is_some_and(|(token, _)| matches!(token, Token::Sign | Token::Word))
                && self.next_words() == Some(wanted);
        self.at += usize::from(is_it);
        is_it
    }

    fn needs(&mut self, wanted: &str, why: &str) -> Result<(), String> {
        if self.takes(wanted) {
            return Ok(());
        }
        let found =
            self.next_words().map_or("the formula ends".into(), |next| format!("“{}” stands", short(next)));
        Err(format!("{found} where “{wanted}” should be: {why}"))
    }

    /// Reads what can stand in itself, and stops before that is too deep for any program.
    fn deeper(&mut self, read: impl FnOnce(&mut Self) -> Part) -> Part {
        self.deep += 1;
        if self.deep > DEEPEST {
            return Err("this formula goes too deep: make two properties of it".into());
        }
        let read = read(self)?;
        self.deep -= 1;
        Ok(read)
    }

    fn any(&mut self) -> Part {
        self.deeper(|reader| {
            if !reader.takes("if") {
                return reader.either();
            }
            let asked = reader.yes_or_no(Self::either, "if")?;
            reader.needs("then", "it says what follows")?;
            let (then, one) = reader.any()?;
            reader.needs("else", "it says what counts if not")?;
            let (other, two) = reader.any()?;
            let gives = same(&one, &two, "after then and else")?;
            Ok((Said::If(Box::new([asked, then, other])), gives))
        })
    }

    fn yes_or_no(&mut self, read: impl FnOnce(&mut Self) -> Part, word: &str) -> Result<Said, String> {
        let (said, gives) = read(self)?;
        is_yes_or_no(&gives, word)?;
        Ok(said)
    }

    fn either(&mut self) -> Part {
        self.joined("or", Sign::Or, Self::all)
    }

    fn all(&mut self) -> Part {
        self.joined("and", Sign::And, Self::denied)
    }

    fn joined(&mut self, word: &str, sign: Sign, read: fn(&mut Self) -> Part) -> Part {
        let (mut said, mut gives) = read(self)?;
        while self.takes(word) {
            is_yes_or_no(&gives, word)?;
            let next = self.yes_or_no(read, word)?;
            (said, gives) = (Said::Two(Box::new(said), sign, Box::new(next)), Gives::YesNo);
        }
        Ok((said, gives))
    }

    fn denied(&mut self) -> Part {
        if !self.takes("not") {
            return self.compared();
        }
        self.deeper(|reader| {
            let said = reader.yes_or_no(Self::denied, "not")?;
            Ok((Said::Not(Box::new(said)), Gives::YesNo))
        })
    }

    fn sign(&mut self, all: &[(&str, Sign)]) -> Option<Sign> {
        all.iter().find(|(word, _)| self.takes(word)).map(|(_, sign)| *sign)
    }

    fn compared(&mut self) -> Part {
        const ALL: [(&str, Sign); 6] = [
            ("=", Sign::Is),
            ("!=", Sign::IsNot),
            ("<", Sign::Less),
            ("<=", Sign::AtMost),
            (">", Sign::More),
            (">=", Sign::AtLeast),
        ];
        let first = self.sum()?;
        let Some(sign) = self.sign(&ALL) else { return Ok(first) };
        let second = self.sum()?;
        if self.sign(&ALL).is_some() {
            return Err(
                "two values are compared at a time, two at a time again with “and” between them".into()
            );
        }
        let ((mut one, a), (mut two, b)) = (first, second);
        let is_order = !matches!(sign, Sign::Is | Sign::IsNot);
        self.choice_of(&a, &mut two)?;
        self.choice_of(&b, &mut one)?;
        let is_literal = |said: &Said| matches!(said, Said::Words(_));
        match (&a, &b) {
            (Gives::People, Gives::Words(_)) | (Gives::Words(_), Gives::People)
                if is_literal(&one) || is_literal(&two) =>
            {
                return Err(
                    "people are compared only with other people of the page, and not with words".into()
                );
            }
            _ => drop(same(&a, &b, "on both sides")?),
        }
        if is_order && !matches!(a, Gives::Number(_) | Gives::Day { .. }) {
            return Err(format!("nobody can say which is larger: this is {}", a.word()));
        }
        Ok((Said::Two(Box::new(one), sign, Box::new(two)), Gives::YesNo))
    }

    /// Words beside a choice must be one of the choices. An older word becomes the one of now.
    fn choice_of(&self, beside: &Gives, said: &mut Said) -> Result<(), String> {
        let (Gives::Words(Some(id)), Said::Words(word)) = (beside, said) else { return Ok(()) };
        let Some(property) = self.properties.iter().find(|one| one.id == *id) else { return Ok(()) };
        if property.choices.iter().all(|one| one.removed) {
            return Ok(());
        }
        let Some(choice) = property.choice(word).filter(|choice| !choice.removed) else {
            return Err(format!("{} has no choice “{}”", short(property.called()), short(word)));
        };
        word.clone_from(&choice.word);
        Ok(())
    }

    fn sum(&mut self) -> Part {
        let (mut said, mut gives) = self.product()?;
        while let Some(sign) = self.sign(&[("+", Sign::Plus), ("-", Sign::Minus)]) {
            let (next, other) = self.product()?;
            gives = added((&self.said_as(&said), &gives), sign, (&self.said_as(&next), &other))?;
            said = Said::Two(Box::new(said), sign, Box::new(next));
        }
        Ok((said, gives))
    }

    /// How a message names a value: by its property if it is one.
    fn said_as(&self, said: &Said) -> String {
        let Said::Property(id) = said else { return "this".into() };
        self.properties.iter().find(|one| one.id == *id).map_or("this".into(), |one| short(one.called()))
    }

    fn product(&mut self) -> Part {
        let (mut said, mut gives) = self.signed()?;
        while let Some(sign) = self.sign(&[("*", Sign::Times), ("/", Sign::Over)]) {
            let (next, other) = self.signed()?;
            let done = "multiplied or divided";
            let one = unit_of(&self.said_as(&said), &gives, done)?;
            let two = unit_of(&self.said_as(&next), &other, done)?;
            gives = Gives::Number(one.with(&two, if sign == Sign::Times { 1 } else { -1 }));
            said = Said::Two(Box::new(said), sign, Box::new(next));
        }
        Ok((said, gives))
    }

    fn signed(&mut self) -> Part {
        if !self.takes("-") {
            return self.one();
        }
        self.deeper(|reader| {
            let (said, gives) = reader.signed()?;
            let unit = unit_of(&reader.said_as(&said), &gives, "below zero")?;
            Ok((Said::Minus(Box::new(said)), Gives::Number(unit)))
        })
    }

    fn one(&mut self) -> Part {
        let Some((token, place)) = self.tokens.get(self.at).cloned() else {
            return Err("the formula ends where a value should follow".into());
        };
        self.values += 1;
        if self.values > MOST_VALUES {
            return Err(format!("a formula has at most {MOST_VALUES} values: make two properties of it"));
        }
        let words = &self.text[place.clone()];
        let inner = || words[1..words.len() - 1].trim();
        self.at += 1;
        match token {
            Token::Day => {
                let day = Moment::read(words).ok_or_else(|| format!("there is no day {words}"))?;
                Ok((Said::Day(day), Gives::Day { has_time: false }))
            }
            Token::Quoted => Ok((Said::Words(words[1..words.len() - 1].into()), Gives::Words(None))),
            Token::Name => self.named(place, inner()),
            Token::Id => {
                let found = self.properties.iter().find(|one| one.id == inner());
                let property = found.ok_or_else(|| {
                    format!("this formula names `{}`, and nothing here has that id", inner())
                })?;
                self.found(place, property)
            }
            Token::Sign if words == "(" => {
                let read = self.any()?;
                self.needs(")", "each bracket is closed again")?;
                Ok(read)
            }
            Token::Sign => {
                self.at -= 1;
                Err(format!("“{words}” stands where a value should be"))
            }
            Token::Word
                if self.tokens.get(self.at).is_some_and(|(_, next)| &self.text[next.clone()] == "(") =>
            {
                self.asked(words)
            }
            Token::Word if matches!(words, "yes" | "no") => Ok((Said::YesNo(words == "yes"), Gives::YesNo)),
            Token::Word if KEPT.contains(&words) => Err(format!("“{words}” stands where a value should be")),
            Token::Word if words.starts_with(|sign: char| sign.is_ascii_digit()) => {
                match Exact::read(words) {
                    Some(Some(number)) => Ok((Said::Number(number), Gives::Number(Unit::ANY))),
                    Some(None) => Err(format!("the number {} is too long to reckon with", short(words))),
                    None => {
                        Err(format!("“{}” is no number. A name that begins so stands in [ ]", short(words)))
                    }
                }
            }
            Token::Word => {
                let mut name = words.to_owned();
                let mut end = place.end;
                while let Some((Token::Word, next)) = self.tokens.get(self.at).cloned() {
                    let word = &self.text[next.clone()];
                    if KEPT.contains(&word) {
                        break;
                    }
                    name = format!("{name} {word}");
                    end = next.end;
                    self.at += 1;
                }
                self.named(place.start..end, &name)
            }
        }
    }

    fn named(&mut self, place: Range<usize>, name: &str) -> Part {
        let used = || self.properties.iter().filter(|one| !one.removed);
        let mut called = used().filter(|one| one.called().trim() == name);
        let found = match (called.next(), called.next()) {
            (Some(_), Some(_)) => {
                return Err(format!("two things here are called “{}”: give one another name", short(name)));
            }
            (first, _) => first.or_else(|| used().find(|one| one.has(name))),
        };
        if let Some(property) = found {
            return self.found(place, property);
        }
        if self.properties.iter().any(|one| one.called() == name || one.has(name)) {
            return Err(format!("“{}” was taken off", short(name)));
        }
        let all: Vec<&str> = used().map(Property::called).collect();
        let known = if all.is_empty() { "nothing yet".into() } else { short(&all.join(", ")) };
        Err(format!("nothing here is called “{}”. There is: {known}", short(name)))
    }

    fn found(&mut self, place: Range<usize>, property: &Property) -> Part {
        if property.removed {
            return Err(format!("“{}” was taken off", short(property.called())));
        }
        if self.open.contains(&property.id) {
            self.waits = Some(property.id.clone());
            return Err("nobody knows yet what it gives".into());
        }
        self.named.push((place, property.id.clone()));
        Ok((Said::Property(property.id.clone()), of_property(property)))
    }

    /// One of the words that stand before a bracket.
    fn asked(&mut self, word: &str) -> Part {
        self.at += 1;
        let close = |reader: &mut Self| reader.needs(")", &format!("it ends {word}"));
        match word {
            "empty" => {
                let help = || "empty asks for one property, such as empty(Stock)".to_owned();
                let (said, _) = self.one().map_err(|why| format!("{why}. {}", help()))?;
                let Said::Property(id) = said else { return Err(help()) };
                if self.next_words() != Some(")") {
                    return Err(help());
                }
                close(self)?;
                Ok((Said::Empty(id), Gives::YesNo))
            }
            "round" => {
                let (said, gives) = self.any().map_err(|why| format!("round needs a number: {why}"))?;
                let unit = unit_of(&self.said_as(&said), &gives, "rounded")?;
                let mut places = 0;
                if self.takes(",") {
                    let given = self.next_words().and_then(|word| word.parse().ok());
                    let help = format!("the places of round are a whole number from 0 to {}", Exact::PLACES);
                    places = given.filter(|places| *places <= Exact::PLACES).ok_or(help)?;
                    self.at += 1;
                }
                close(self)?;
                Ok((Said::Round(Box::new(said), places), Gives::Number(unit)))
            }
            "min" | "max" => {
                let (first, mut gives) = self.any()?;
                let mut all = vec![first];
                while self.takes(",") {
                    let (next, other) = self.any()?;
                    gives = same(&gives, &other, &format!("in {word}"))?;
                    all.push(next);
                }
                if !matches!(gives, Gives::Number(_) | Gives::Day { .. }) {
                    return Err(format!("nobody can say which is larger: this is {}", gives.word()));
                }
                close(self)?;
                Ok((Said::One(all, word == "max"), gives))
            }
            "hours" | "minutes" => {
                let (said, gives) = self.any()?;
                let days = Unit::read(Some("days"));
                if gives != Gives::Number(days) {
                    return Err(format!("{word} turns days into {word}, such as {word}(Ends - Begins)"));
                }
                close(self)?;
                let (many, unit) = if word == "hours" { (24, "h") } else { (24 * 60, "min") };
                let many = Exact::of(many, 1).ok_or("this never happens")?;
                let said = Said::Two(Box::new(said), Sign::Times, Box::new(Said::Number(many)));
                Ok((said, Gives::Number(Unit::read(Some(unit)))))
            }
            word => Err(format!("“{}” cannot stand before a bracket: {KNOWN}", short(word))),
        }
    }
}

fn is_yes_or_no(gives: &Gives, word: &str) -> Result<(), String> {
    let why = || match gives {
        Gives::Nothing(why) => why.clone(),
        other => format!("this is {}", other.word()),
    };
    (*gives == Gives::YesNo).then_some(()).ok_or_else(|| format!("“{word}” needs yes or no: {}", why()))
}

fn unit_of(said: &str, gives: &Gives, done: &str) -> Result<Unit, String> {
    match gives {
        Gives::Number(unit) => Ok(unit.clone()),
        Gives::Nothing(why) => Err(format!("this cannot be {done}: {why}")),
        other => Err(format!("only a number can be {done}, and {said} is {}", other.word())),
    }
}

/// What two values are that stand for each other.
fn same(one: &Gives, two: &Gives, place: &str) -> Result<Gives, String> {
    match (one, two) {
        (Gives::Nothing(why), _) | (_, Gives::Nothing(why)) => {
            Err(format!("nothing but empty(…) can be asked here: {why}"))
        }
        (Gives::Number(one), Gives::Number(two)) => {
            one.both(two).map(Gives::Number).map_err(|two| two_units(&two, place))
        }
        (Gives::Day { has_time: one }, Gives::Day { has_time: two }) => {
            Ok(Gives::Day { has_time: *one || *two })
        }
        (Gives::Words(one), Gives::Words(two)) => Ok(Gives::Words(one.clone().filter(|_| one == two))),
        (one, two) if one == two => Ok(one.clone()),
        _ => Err(format!(
            "{place} must stand the same kind of value: here are {} and {}",
            one.word(),
            two.word()
        )),
    }
}

fn two_units((one, two): &(String, String), place: &str) -> String {
    format!("{place} are {} and {}, and nothing turns one unit into another", short(one), short(two))
}

fn added((left, one): (&str, &Gives), sign: Sign, (right, two): (&str, &Gives)) -> Result<Gives, String> {
    let days = Unit::read(Some("days"));
    match (one, two) {
        (Gives::Day { .. }, Gives::Day { .. }) if sign == Sign::Minus => Ok(Gives::Number(days)),
        (Gives::Day { .. }, Gives::Day { .. }) => {
            Err("a day cannot be added to a day, only a number of days".into())
        }
        (Gives::Number(_), Gives::Day { .. }) if sign == Sign::Minus => {
            Err("nothing can be left of a number after a day is taken from it".into())
        }
        (day @ Gives::Day { .. }, Gives::Number(unit)) | (Gives::Number(unit), day @ Gives::Day { .. }) => {
            if unit.is_any() || unit.is_none() || *unit == days {
                Ok(day.clone())
            } else {
                Err(format!("a day moves by a number of days, and not by {}", short(&unit.called())))
            }
        }
        _ => {
            let (one, two) = (unit_of(left, one, "added")?, unit_of(right, two, "added")?);
            one.both(&two).map(Gives::Number).map_err(|two| two_units(&two, "on both sides"))
        }
    }
}
