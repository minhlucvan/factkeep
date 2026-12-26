use std::ops::Range;

use similar::{Algorithm, DiffOp, capture_diff_slices};

/// Longer texts are not joined, because comparing them could take minutes.
const LINES: usize = 20_000;

/// Lines of the base, and what one side has in their place.
struct Change<'a> {
    of: Range<usize>,
    now: Vec<&'a str>,
}

/// Joins two texts that both began as `base`. `None` if they changed the same place or lines beside each other in two
/// ways, or if they are too long to compare.
pub fn joined_lines(base: &str, one: &str, other: &str) -> Option<String> {
    if one == other || other == base {
        return Some(one.into());
    }
    if one == base {
        return Some(other.into());
    }
    let base: Vec<&str> = base.split_inclusive('\n').collect();
    let (one, other) = (changes(&base, one)?, changes(&base, other)?);
    let (mut one, mut other) = (one.into_iter().peekable(), other.into_iter().peekable());
    let (mut text, mut at) = (String::new(), 0);
    loop {
        let next = match (one.peek(), other.peek()) {
            (None, None) => break,
            (Some(a), Some(b)) if a.of == b.of && a.now == b.now => {
                other.next();
                one.next()
            }
            // At least one line that nobody changed must stand between them.
            (Some(a), Some(b)) if a.of.end < b.of.start => one.next(),
            (Some(a), Some(b)) if b.of.end < a.of.start => other.next(),
            (Some(_), Some(_)) => return None,
            (Some(_), None) => one.next(),
            (None, Some(_)) => other.next(),
        }?;
        text.extend(base[at..next.of.start].iter().copied());
        text.extend(next.now);
        at = next.of.end;
    }
    text.extend(base[at..].iter().copied());
    Some(text)
}

fn changes<'a>(base: &[&str], text: &'a str) -> Option<Vec<Change<'a>>> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = base.iter().zip(&lines).take_while(|(old, new)| old == new).count();
    let (old, new) = (&base[start..], &lines[start..]);
    let end = old.iter().rev().zip(new.iter().rev()).take_while(|(old, new)| old == new).count();
    let (old, new) = (&old[..old.len() - end], &new[..new.len() - end]);
    if old.len() + new.len() > LINES {
        return None;
    }
    let change = |op: &DiffOp| Change {
        of: start + op.old_range().start..start + op.old_range().end,
        now: new[op.new_range()].to_vec(),
    };
    let ops = capture_diff_slices(Algorithm::Myers, old, new);
    Some(ops.iter().filter(|op| !matches!(op, DiffOp::Equal { .. })).map(change).collect())
}
