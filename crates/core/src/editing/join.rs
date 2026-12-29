use std::ops::Range;

use super::{Clash, Left, Part, parts, saved};

/// How many pairs of parts are compared at most, to find what stayed the same. Beyond it, all in between counts as
/// changed.
const MOST_PAIRS: usize = 4_000_000;

/// Parts that someone changed: which old ones, and which new ones stand there now. Without old ones, something was added.
#[derive(Clone)]
pub(crate) struct Change {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

/// Joins what two people did to the same page, part by part.
///
/// # Errors
///
/// The places where both changed the same part. Nobody's words are chosen over the other's here.
pub fn joined(base: &str, mine: &str, theirs: &str) -> Result<String, Vec<Clash>> {
    let read = [base, mine, theirs].map(parts);
    let words = |text: &str, parts: &[Part]| -> Vec<String> {
        parts.iter().map(|part| text[part.at.clone()].to_owned()).collect()
    };
    let [old, own, other] = [words(base, &read[0]), words(mine, &read[1]), words(theirs, &read[2])];
    let in_theirs = stayed(&old, &other);
    let mut my = changes(&stayed(&old, &own), own.len()).into_iter().peekable();
    let mut their = changes(&in_theirs, other.len()).into_iter().peekable();
    let (mut left, mut clashes) = (Vec::new(), Vec::new());
    let mut at = 0;
    loop {
        // What the other one added here comes first. Both stay.
        while let Some(added) = their.next_if(|change| change.old == (at..at)) {
            left.extend(added.new.map(Left::Same));
        }
        while let Some(added) = my.next_if(|change| change.old == (at..at)) {
            left.extend(read[1][added.new].iter().map(|part| Left::New(None, part.kind.clone())));
        }
        if at == old.len() {
            break;
        }
        // Everything that touches the same old parts.
        let (mut end, mut ours, mut others) = (at, Vec::new(), Vec::new());
        loop {
            let near = |change: &Change| change.old.start < end.max(at + 1);
            let (one, two) = (my.next_if(near), their.next_if(near));
            if one.is_none() && two.is_none() {
                break;
            }
            end = [&one, &two].into_iter().flatten().fold(end, |end, change| end.max(change.old.end));
            ours.extend(one);
            others.extend(two);
        }
        if ours.is_empty() {
            match others.is_empty() {
                true => left.extend(in_theirs[at].map(Left::Same)),
                false => left.extend(others.into_iter().flat_map(|change| change.new).map(Left::Same)),
            }
        } else if others.is_empty() {
            for change in ours {
                let was =
                    (change.old.len() == change.new.len()).then(|| in_theirs[change.old.start]).flatten();
                left.extend(read[1][change.new].iter().map(|part| Left::New(was, part.kind.clone())));
            }
        } else {
            // With the parts that this person left as they were, else choosing one side would lose them.
            let told = |words: &[String], changes: &[Change]| {
                let mut told: Vec<String> = Vec::new();
                let mut from = at;
                for change in changes {
                    told.extend_from_slice(&old[from..change.old.start]);
                    told.extend_from_slice(&words[change.new.clone()]);
                    from = change.old.end;
                }
                told.extend_from_slice(&old[from..end]);
                told.join("\n\n")
            };
            let (mine, theirs) = (told(&own, &ours), told(&other, &others));
            if mine == theirs {
                left.extend(others.into_iter().flat_map(|change| change.new).map(Left::Same));
            } else {
                clashes.push(Clash { before: old[at..end].join("\n\n"), mine, theirs });
            }
        }
        at = end.max(at + 1);
    }
    if !clashes.is_empty() {
        return Err(clashes);
    }
    saved(theirs, &left).map_err(|_| {
        // Each part alone can be said, and together they cannot. Then a person has to look at the whole page.
        vec![Clash { before: base.into(), mine: mine.into(), theirs: theirs.into() }]
    })
}

/// What someone changed, in order. If there are as many parts as before, each stands for the one that was there.
pub(crate) fn changes(stayed: &[Option<usize>], new: usize) -> Vec<Change> {
    let mut found = Vec::new();
    let (mut old_from, mut new_from) = (0, 0);
    let anchors = stayed.iter().enumerate().filter_map(|(old, now)| Some((old, (*now)?)));
    for (old, now) in anchors.chain([(stayed.len(), new)]) {
        let change = Change { old: old_from..old, new: new_from..now };
        if change.old.len() == change.new.len() {
            let pairs = change.old.zip(change.new);
            found.extend(pairs.map(|(old, new)| Change { old: old..old + 1, new: new..new + 1 }));
        } else {
            found.push(change);
        }
        (old_from, new_from) = (old + 1, now + 1);
    }
    found
}

/// For each old part, where it stands now if it stayed the same. In order, so a part that moved is a change.
pub(crate) fn stayed(old: &[String], new: &[String]) -> Vec<Option<usize>> {
    let start = old.iter().zip(new).take_while(|(old, new)| old == new).count();
    let end =
        old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(old, new)| old == new).count();
    let mut found: Vec<Option<usize>> = (0..start).map(Some).collect();
    let (left, right) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    if left.len().saturating_mul(right.len()) <= MOST_PAIRS {
        // How many parts are the same from here on, for each pair of places.
        let wide = right.len() + 1;
        let mut most = vec![0_u32; (left.len() + 1) * wide];
        for one in (0..left.len()).rev() {
            for two in (0..right.len()).rev() {
                let here = one * wide + two;
                most[here] = if left[one] == right[two] {
                    most[here + wide + 1] + 1
                } else {
                    most[here + wide].max(most[here + 1])
                };
            }
        }
        let mut two = 0;
        for one in 0..left.len() {
            let wanted = most[one * wide + two];
            while two < right.len() && left[one] != right[two] && most[one * wide + two + 1] == wanted {
                two += 1;
            }
            let same = two < right.len() && left[one] == right[two];
            found.push(same.then_some(start + two));
            two += usize::from(same);
        }
    } else {
        found.resize(old.len() - end, None);
    }
    found.extend((new.len() - end..new.len()).map(Some));
    found
}
