//! Comparing two versions of a file, place by place.

use std::collections::{HashMap, VecDeque};

use crate::{Content, Difference, Piece, Place};

/// How far ahead a changed paragraph looks for its old form.
const NEAR: usize = 32;

/// Says for each place of two versions whether it is the same, changed, added or gone.
///
/// Cells are matched by their address. Paragraphs are matched by their words first, because their numbers move when
/// one is put in. What is new comes in the order of the new version, and then all that is gone.
pub fn compare<'a>(old: &'a [Piece], new: &'a [Piece]) -> Vec<Difference<'a>> {
    let is_cell = |piece: &Piece| matches!(piece.place, Place::Cell { .. });
    let partners = if old.iter().chain(new).all(is_cell) { by_address(old, new) } else { by_words(old, new) };
    let mut left = vec![true; old.len()];
    let mut differences = Vec::with_capacity(new.len());
    for (piece, partner) in new.iter().zip(partners) {
        let known = partner.and_then(|index| Some((old.get(index)?, left.get_mut(index)?)));
        differences.push(match known {
            Some((known, left)) => {
                *left = false;
                if known.content == piece.content {
                    Difference::Same { old: known, new: piece }
                } else {
                    Difference::Changed { old: known, new: piece }
                }
            }
            None => Difference::Added(piece),
        });
    }
    differences
        .extend(old.iter().zip(left).filter(|(_, left)| *left).map(|(piece, _)| Difference::Gone(piece)));
    differences
}

fn by_address(old: &[Piece], new: &[Piece]) -> Vec<Option<usize>> {
    let known: HashMap<&Place, usize> =
        old.iter().enumerate().map(|(index, piece)| (&piece.place, index)).collect();
    new.iter().map(|piece| known.get(&piece.place).copied()).collect()
}

/// Gives each new paragraph its old one, if there is one.
fn by_words(old: &[Piece], new: &[Piece]) -> Vec<Option<usize>> {
    let same = |(a, b): &(&Piece, &Piece)| a.content == b.content;
    let head = old.iter().zip(new).take_while(same).count();
    let most = old.len().min(new.len()) - head;
    let tail = old.iter().rev().zip(new.iter().rev()).take(most).take_while(same).count();
    let mut by_content: HashMap<&Content, VecDeque<usize>> = HashMap::new();
    for (index, piece) in old.iter().enumerate().take(old.len() - tail).skip(head) {
        by_content.entry(&piece.content).or_default().push_back(index);
    }
    let mut partners: Vec<Option<usize>> = Vec::with_capacity(new.len());
    for (index, piece) in new.iter().enumerate() {
        partners.push(if index < head {
            Some(index)
        } else if index >= new.len() - tail {
            Some(index + old.len() - new.len())
        } else {
            by_content.get_mut(&piece.content).and_then(VecDeque::pop_front)
        });
    }
    pair_changed(old, new, &mut partners);
    partners
}

/// Pairs the paragraphs that are left between the same neighbours, if they share enough words.
fn pair_changed(old: &[Piece], new: &[Piece], partners: &mut [Option<usize>]) {
    let mut free = vec![true; old.len()];
    for partner in partners.iter().flatten() {
        if let Some(free) = free.get_mut(*partner) {
            *free = false;
        }
    }
    let is_free = |free: &[bool], index: usize| free.get(index).copied().unwrap_or(false);
    // The old paragraph to look at next.
    let mut next = 0;
    for index in 0..new.len() {
        match partners.get(index).copied().flatten() {
            Some(partner) => next = partner + 1,
            None => {
                let best = (next..old.len().min(next + NEAR))
                    .take_while(|at| is_free(&free, *at))
                    .filter_map(|at| Some((at, alike(&old.get(at)?.content, &new.get(index)?.content))))
                    .fold(None, |best: Option<(usize, usize)>, (at, share)| {
                        if share >= 33 && best.is_none_or(|(_, known)| share > known) {
                            Some((at, share))
                        } else {
                            best
                        }
                    });
                if let (Some((at, _)), Some(partner)) = (best, partners.get_mut(index)) {
                    *partner = Some(at);
                    free.iter_mut().skip(at).take(1).for_each(|free| *free = false);
                    next = at + 1;
                }
            }
        }
    }
}

/// How many of a hundred words two pieces share.
fn alike(old: &Content, new: &Content) -> usize {
    let (old, new) = (old.to_string(), new.to_string());
    let mut words: HashMap<&str, usize> = HashMap::new();
    let mut all = 0;
    for word in old.split_whitespace() {
        *words.entry(word).or_default() += 1;
        all += 1;
    }
    let mut shared = 0_usize;
    for word in new.split_whitespace() {
        all += 1;
        if let Some(count) = words.get_mut(word).filter(|count| **count > 0) {
            *count -= 1;
            shared += 1;
        }
    }
    (200 * shared).checked_div(all).unwrap_or_default()
}
