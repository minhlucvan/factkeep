use super::*;

/// Scenario: ties: Numbers as people write them
/// Scenario: ties: Words that nobody can read for sure
#[test]
fn a_number_is_read_in_every_way() {
    use Judged::{Agrees, Differs, Unsure};
    for (words, value, wanted) in [
        ("1.50", "1.50", Agrees),
        ("1,50", "1.50", Agrees),
        ("1.5", "1.50", Agrees),
        ("1,50", "1.60", Differs),
        ("1.500", "1500", Agrees),
        ("1.500", "1.5", Agrees),
        ("1.500", "1.60", Differs),
        ("1,500", "1500", Agrees),
        ("1 500", "1500", Agrees),
        ("1\u{a0}500,5", "1500.5", Agrees),
        ("1'500", "1500", Agrees),
        ("1'500", "1.5", Differs),
        ("1,234.50", "1234.5", Agrees),
        ("1.234,50", "1234.5", Agrees),
        ("1.234.567", "1234567", Agrees),
        ("0", "-0.00", Agrees),
        ("+3", "3", Agrees),
        ("-3", "3", Differs),
        ("12345678901234567891", "12345678901234567890", Differs),
        ("0.1000000000000000000001", "0.1", Differs),
        ("11 April", "11", Unsure),
        ("about 5", "5", Unsure),
        ("1.5 million", "1500000", Unsure),
        ("1.2.3", "1.2", Unsure),
        ("1,2,3", "123", Unsure),
        ("1.50", "cheap", Unsure),
        ("5.", "5", Unsure),
        ("", "5", Unsure),
        ("1.50", "1e3", Unsure),
        ("١", "1", Unsure),
    ] {
        assert_eq!(judged(words, value), wanted, "{words} for {value}");
    }
}

/// Scenario: ties: A price changes
/// Scenario: ties: Nobody can know how to write it
#[test]
fn the_new_number_is_written_as_the_old_one_was() {
    for (words, old, new, wanted) in [
        ("1,50", "1.50", "1.80", Some("1,80")),
        ("1.5", "1.50", "1.80", Some("1.8")),
        ("1,50", "1.5", "1.8", Some("1,80")),
        ("1.500", "1500", "2000", Some("2.000")),
        ("1.500", "1500", "2000.5", Some("2.000,5")),
        ("1,500", "1500", "2000.5", Some("2,000.5")),
        ("1 500", "1500", "12000", Some("12 000")),
        ("1 500", "1500", "1500.5", None),
        ("40", "40", "38", Some("38")),
        ("40", "40", "40.5", None),
        ("40", "40.00", "41.00", Some("41")),
        ("1.500", "1.5", "1.8", Some("1.8")),
        ("1.500", "1.500", "1.800", Some("1.800")),
        ("1,50", "1.60", "1.80", None),
        ("999", "999", "1200", Some("1200")),
        ("1.500", "1500", "900", Some("900")),
        ("3", "3", "-3", Some("-3")),
        ("1.50", "1.50", "soon", None),
    ] {
        assert_eq!(rewritten(words, old, new).as_deref(), wanted, "{words}: {old} becomes {new}");
    }
}

#[test]
fn a_property_that_can_be_read_in_two_ways_says_which() {
    for (value, wanted) in [
        ("1.500", Some("1.5")),
        ("-12.000", Some("-12")),
        ("1.50", None),
        ("1500", None),
        ("0.125", None),
        ("1234.500", None),
    ] {
        assert_eq!(read_as(value).as_deref(), wanted, "{value}");
    }
    for (words, wanted) in [
        ("1,50", Some("1.50")),
        ("1,500", None),
        ("1.234,50", Some("1234.50")),
        ("1 500", Some("1500")),
        ("soon", None),
    ] {
        assert_eq!(only_reading(words).as_deref(), wanted, "{words}");
    }
}

#[test]
fn a_unit_stands_before_or_behind() {
    for (words, wanted) in [
        ("1.50 EUR", Some("1.50")),
        ("EUR 1.50", Some("1.50")),
        ("1,50EUR", Some("1,50")),
        ("1.50 USD", None),
        ("1.50 eur", None),
        ("EUR", None),
        ("1.50", None),
        ("about 5 EUR", None),
    ] {
        assert_eq!(without_unit(words, "EUR"), wanted, "{words}");
    }
    assert_eq!(without_unit("1.50", ""), None);
}

#[test]
fn numbers_stand_in_their_order() {
    let order = ["-10.5", "-2", "-0.25", "0", "0.05", "0.5", "9", "10", "10.01", "99999999999999999999"];
    for (at, one) in order.iter().enumerate() {
        for (other, two) in order.iter().enumerate() {
            let compared = Digits::held(one).unwrap().cmp(&Digits::held(two).unwrap());
            assert_eq!(compared, at.cmp(&other), "{one} and {two}");
        }
    }
}

/// The same numbers on each run, and spread over all sizes.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % most
    }

    /// A number with this many places, as a property holds it.
    fn number(&mut self, places: usize) -> String {
        let size = 10_u64.pow(u32::try_from(self.below(7)).unwrap() + 1);
        let digits = format!("{:0>width$}", self.below(size), width = places + 1);
        let (whole, part) = digits.split_at(digits.len() - places);
        if places == 0 { whole.to_owned() } else { format!("{whole}.{part}") }
    }
}

/// Written here once more, in another way than the program does it.
fn written(value: &str, point: char, group: Option<char>) -> String {
    let (whole, part) = value.split_once('.').map_or((value, None), |(whole, part)| (whole, Some(part)));
    let mut groups: Vec<&str> =
        whole.as_bytes().rchunks(3).map(|one| std::str::from_utf8(one).unwrap()).collect();
    groups.reverse();
    let whole = groups.join(&group.map(String::from).unwrap_or_default());
    part.map_or_else(|| whole.clone(), |part| format!("{whole}{point}{part}"))
}

/// Scenario: ties: Random numbers
#[test]
fn random_numbers_give_no_false_alarm_and_no_wrong_number() {
    let mut dice = Dice(7);
    let ways = [('.', None), (',', None), ('.', Some(',')), (',', Some('.')), (',', Some(' '))];
    let same = |one: &str, two: &str| Digits::held(one) == Digits::held(two);
    let (mut left, mut missed) = (0, 0);
    for _ in 0..100_000 {
        let (point, group) = ways[usize::try_from(dice.below(5)).unwrap()];
        let places = usize::try_from(dice.below(4)).unwrap();
        let (old, new) = (dice.number(places), dice.number(places));
        let words = written(&old, point, group);
        assert_eq!(judged(&words, &old), Judged::Agrees, "{words} is {old}");
        if !same(&old, &new) && judged(&words, &new) == Judged::Agrees {
            // The one thing that is missed: wrong by exactly a thousand.
            missed += 1;
        }
        match rewritten(&words, &old, &new) {
            Some(made) => {
                assert_eq!(judged(&made, &new), Judged::Agrees, "{words}: {old} becomes {new}, not {made}");
                // It is what somebody who writes in this way would have written. A short number shows no groups.
                let group = group.filter(|group| words.contains(*group));
                assert_eq!(made, written(&new, point, group), "{words}: {old} becomes {new}");
            }
            None => left += 1,
        }
    }
    assert!(missed < 100, "{missed}");
    assert!(left < 1_000, "{left} are left to a person");
    println!("{left} left to a person, {missed} missed");
}
