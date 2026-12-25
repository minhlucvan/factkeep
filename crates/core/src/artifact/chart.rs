use super::Grid;

/// A chart of one column of a table.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// A line through the points. Otherwise one bar for each row.
    pub line: bool,
    /// The column that names each point.
    pub label: String,
    /// The column that holds the numbers.
    pub value: String,
    /// The table it shows, as a block of the same artifact.
    pub table: usize,
    /// The label and number of each row, in order.
    pub points: Vec<(String, f64)>,
}

/// More points than this are no picture any more.
pub(super) const MOST_POINTS: usize = 2_000;
/// How many charts one document can have. Each repeats a table, so a short text could grow without end.
pub(super) const MOST_CHARTS: usize = 50;

/// Reads a chart block, such as `type: bar`, `label: Channel` and `value: Spend`, one on each line.
pub(super) fn chart(text: &str, above: Option<(usize, &Grid)>) -> Result<Chart, String> {
    let field = |name: &str| {
        let lines = text.lines().filter_map(|line| line.split_once(':'));
        let found =
            lines.map(|(field, value)| (field.trim(), value.trim())).find(|(field, _)| *field == name);
        found
            .map(|(_, value)| value.to_owned())
            .ok_or(format!("a chart needs a line that starts with `{name}`"))
    };
    let line = match field("type")?.as_str() {
        "bar" => false,
        "line" => true,
        other => return Err(format!("`{other}` is not a chart type: use `bar` or `line`")),
    };
    let (label, value) = (field("label")?, field("value")?);
    let (table, grid) = above.ok_or("a chart shows the table above it, and there is none")?;
    let column = |name: &str| {
        let found = grid.columns.iter().position(|column| column == name);
        found.ok_or(format!("the table above has no column named `{name}`"))
    };
    if grid.rows.len() > MOST_POINTS {
        return Err(format!(
            "a chart can show {MOST_POINTS} rows, and the table above has {}",
            grid.rows.len()
        ));
    }
    let (labels, values) = (column(&label)?, column(&value)?);
    let point = |row: &Vec<String>| {
        let shown = &row[values];
        let value = number(shown).ok_or(format!("`{shown}` is not a number, in row `{}`", row[labels]));
        Ok((row[labels].clone(), value?))
    };
    let points = grid.rows.iter().map(point).collect::<Result<_, String>>()?;
    Ok(Chart { line, label, value, table, points })
}

/// The lines of a chart block that [`chart`] does not use.
pub(super) fn without_meaning(text: &str) -> Vec<String> {
    let mut wanted = vec!["type", "label", "value"];
    let used = |line: &&str| {
        let name = line.split_once(':').map(|(name, _)| name.trim());
        let at = wanted.iter().position(|wanted| Some(*wanted) == name);
        at.map(|at| wanted.remove(at)).is_none()
    };
    text.lines().filter(used).map(str::to_owned).collect()
}

/// The number that a cell or a passage shows, without its currency sign, percent sign or thousands commas.
///
/// Anything unclear, such as `3,5`, is no number: a chart must not guess.
pub fn number(text: &str) -> Option<f64> {
    let text = text.replace('−', "-");
    let digits: String = text.chars().filter(|c| !c.is_whitespace() && !"$€£¥₫%".contains(*c)).collect();
    let (whole, part) = digits.split_once('.').unwrap_or((&digits, "0"));
    let groups: Vec<&str> = whole.strip_prefix('-').unwrap_or(whole).split(',').collect();
    let grouped = groups.len() == 1 || (groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3));
    let all_digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if grouped && all_digits(part) && groups.iter().all(|group| all_digits(group)) {
        digits.replace(',', "").parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Body;

    use super::*;
    use crate::{Block, Shape, blocks};

    fn last(chart: &str) -> Block {
        let table = "| Channel | Spend |\n| - | - |\n| Search | $41,200 |\n| Video | 9.5 |\n";
        let document = format!("## Spend\n\n{table}\n```chart\n{chart}\n```\n");
        blocks(&Body::Markdown(document)).pop().unwrap()
    }

    /// Scenario: artifacts: A chart names two columns
    #[test]
    fn a_chart_reads_the_table_above_it() {
        let Shape::Chart(chart) = last("type: bar\nlabel: Channel\nvalue: Spend").shape else { panic!() };
        let points = vec![("Search".to_owned(), 41_200.0), ("Video".to_owned(), 9.5)];
        let (label, value) = ("Channel".into(), "Spend".into());
        assert_eq!(chart, Chart { line: false, label, value, table: 1, points });
    }

    /// Scenario: artifacts: A chart names a column that is not there
    #[test]
    fn a_chart_that_cannot_be_drawn_is_shown_as_text() {
        for (chart, reason) in [
            ("type: bar\nlabel: Channel\nvalue: Cost", "no column named `Cost`"),
            ("type: pie\nlabel: Channel\nvalue: Spend", "`bar` or `line`"),
            ("type: bar\nlabel: Spend\nvalue: Channel", "`Search` is not a number"),
            ("type: bar", "`label`"),
        ] {
            let block = last(chart);
            let Shape::Code { problem: Some(problem) } = &block.shape else { panic!("{block:?}") };
            assert!(problem.contains(reason), "{problem}");
            assert_eq!(block.text, chart);
        }
        let alone =
            blocks(&Body::Markdown("```chart\ntype: bar\nlabel: A\nvalue: B\n```\n".into())).remove(0);
        assert!(matches!(alone.shape, Shape::Code { problem: Some(problem) } if problem.contains("table")));
    }

    #[test]
    fn numbers_are_read_as_people_write_them() {
        for (text, expected) in [
            ("41,200", Some(41_200.0)),
            ("$1,234.50", Some(1_234.5)),
            ("-3%", Some(-3.0)),
            ("−3 %", Some(-3.0)),
            ("€ 12", Some(12.0)),
            ("", None),
            ("n/a", None),
            ("1.2.3", None),
            ("Q3 2026", None),
            ("3,5", None),
            ("1.234,50", None),
            ("NaN", None),
            ("inf", None),
        ] {
            assert_eq!(number(text), expected, "{text}");
        }
    }
}
