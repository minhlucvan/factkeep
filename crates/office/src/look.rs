//! What a number looks like in a cell. A date in Excel is a number of days, and only the look of its cell says so.

/// How a cell shows a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Number,
    /// A day, a time of day, or both.
    Date { day: bool, time: bool },
    /// Hours that go on after 24.
    Hours,
}

impl Look {
    /// The looks that Excel has built in. Their codes are not in the file.
    pub fn built_in(id: u32) -> Self {
        match id {
            14..=17 | 27..=31 | 36 | 50..=54 | 57 | 58 => Self::Date { day: true, time: false },
            18..=21 | 32..=35 | 45 | 47 | 55 | 56 => Self::Date { day: false, time: true },
            22 => Self::Date { day: true, time: true },
            46 => Self::Hours,
            _ => Self::Number,
        }
    }

    /// Reads a code such as `dd/mm/yyyy hh:mm`.
    pub fn of(code: &str) -> Self {
        let (mut day, mut time, mut month_or_minute) = (false, false, false);
        let mut signs = code.chars();
        while let Some(sign) = signs.next() {
            match sign.to_ascii_lowercase() {
                // Words, a sign to show as it is, and room as wide as a sign.
                '"' => drop(signs.by_ref().find(|sign| *sign == '"')),
                '\\' | '_' | '*' => drop(signs.next()),
                '[' => {
                    let inside: String = signs.by_ref().take_while(|sign| *sign != ']').collect();
                    if !inside.is_empty()
                        && inside.chars().all(|sign| "hms".contains(sign.to_ascii_lowercase()))
                    {
                        return Self::Hours;
                    }
                }
                // What follows is for numbers below zero.
                ';' => break,
                'd' | 'y' => day = true,
                'h' | 's' => time = true,
                'm' => month_or_minute = true,
                _ => {}
            }
        }
        day |= month_or_minute && !time;
        if day || time { Self::Date { day, time } } else { Self::Number }
    }
}

/// Writes a number as short as it can be read back.
pub fn number(value: f64) -> String {
    let size = value.abs();
    if value == 0.0 {
        "0".into()
    } else if (1e-7..1e21).contains(&size) {
        value.to_string()
    } else {
        format!("{value:E}")
    }
}

/// Shows a number as its cell does. What is no date in Excel, such as day 60 of 1900, stays a number.
pub fn shown(value: f64, look: Look, since_1904: bool) -> String {
    let seconds = |days: f64| (days * 86_400.0).round() as i64;
    let clock = |all: i64| format!("{:02}:{:02}:{:02}", all / 3600, all / 60 % 60, all % 60);
    if !(0.0..2_958_466.0).contains(&value) {
        return number(value);
    }
    match look {
        Look::Number => number(value),
        Look::Hours => clock(seconds(value)),
        Look::Date { day, time } => {
            let all = seconds(value) + if since_1904 { 1462 * 86_400 } else { 0 };
            let (days, rest) = (all / 86_400, all % 86_400);
            let date = match days {
                1..=59 => date(days + 1),
                61..=2_958_465 => date(days),
                _ if day => return number(value),
                _ => String::new(),
            };
            match (day, time) {
                (true, true) => format!("{date} {}", clock(rest)),
                (true, false) => date,
                _ => clock(rest),
            }
        }
    }
}

/// The day that many days after 1899-12-30. It counts in years that begin in March, so that a leap day comes last.
fn date(days: i64) -> String {
    let days = days + 693_899;
    let era = days / 146_097;
    let day = days % 146_097;
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let rest = day - (365 * year + year / 4 - year / 100);
    let month = (5 * rest + 2) / 153;
    let day = rest - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
    format!("{:04}-{month:02}-{day:02}", era * 400 + year + next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_says_whether_it_is_a_date() {
        let (day, time) = (Look::Date { day: true, time: false }, Look::Date { day: false, time: true });
        for (code, look) in [
            ("General", Look::Number),
            ("0.00", Look::Number),
            ("#,##0 \"days\"", Look::Number),
            ("[Red]0.0", Look::Number),
            ("0\\d", Look::Number),
            ("0_m", Look::Number),
            ("0;\"y\"yy", Look::Number),
            ("yyyy-mm-dd", day),
            ("mmm", day),
            ("[$-409]d mmm", day),
            ("mm:ss", time),
            ("h AM/PM", time),
            ("d/m/yy h:mm", Look::Date { day: true, time: true }),
            ("[hh]:mm", Look::Hours),
        ] {
            assert_eq!(Look::of(code), look, "{code}");
        }
    }

    #[test]
    fn days_are_counted_as_excel_does() {
        let day = Look::built_in(14);
        for (value, expected) in [
            (1.0, "1900-01-01"),
            (59.0, "1900-02-28"),
            (60.0, "60"),
            (61.0, "1900-03-01"),
            (36_584.0, "2000-02-28"),
            (36_585.0, "2000-02-29"),
            (36_586.0, "2000-03-01"),
            (73_109.0, "2100-02-28"),
            (73_110.0, "2100-03-01"),
            (2_958_465.0, "9999-12-31"),
            (2_958_466.0, "2958466"),
            (-1.0, "-1"),
        ] {
            assert_eq!(shown(value, day, false), expected);
        }
        assert_eq!(shown(0.0, day, true), "1904-01-01");
        // The last half second of a day belongs to the next one.
        assert_eq!(shown(61.999_999, Look::built_in(22), false), "1900-03-02 00:00:00");
    }

    #[test]
    fn a_number_is_short_and_exact() {
        for (value, expected) in [
            (443.0, "443"),
            (0.1, "0.1"),
            (-0.0, "0"),
            (1e21, "1E21"),
            (1.5e-9, "1.5E-9"),
            (1e20, "100000000000000000000"),
        ] {
            assert_eq!(number(value), expected);
            assert_eq!(expected.parse::<f64>().unwrap(), value);
        }
    }
}
