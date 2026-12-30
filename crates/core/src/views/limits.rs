//! What a view may have at most. It is asked before all else, so nobody works on a view that is refused anyway.

use factkeep_contract::{Given, Show, ViewAsk, ViewFile};

use super::slots::{Days, Piece, Slot, alone, pieces};
use super::{Place, ViewFault};

/// Where the view has too much. Each part of it is counted once.
pub(super) fn limits(view: &ViewFile) -> Vec<ViewFault> {
    let mut found = Vec::new();
    let mut most = |at: Place, many: usize, most: usize, what: &str, instead: &str| {
        if many > most {
            let says = format!("these are {many} {what}, and at most {most} are possible: {instead}");
            found.push(ViewFault { at: at.0, says });
        }
    };
    let top = Place::default();
    let elsewhere = "put some into a view of their own";
    most(top.word("can_set"), view.can_set.len(), ViewFile::MOST_NAMES, "settings", "take some out");
    for (name, setting) in &view.can_set {
        let at = top.word("can_set").word(name).word("choices");
        most(at, setting.choices.len(), ViewFile::MOST_CHOICES, "choices", "take some out");
    }
    most(top.word("read"), view.read.len(), ViewFile::MOST_READS, "reads", elsewhere);
    let over = view.read.values().filter(|read| read.over.is_some()).count();
    most(top.word("read"), over, ViewFile::MOST_OVER, "reads with `over`", "take some out");
    // With too many reads there can be any number of these too.
    for (name, read) in view.read.iter().take(ViewFile::MOST_READS) {
        let at = top.word("read").word(name);
        most(at.word("only"), asked(&read.only), ViewFile::MOST_ASKED, "conditions", "take some out");
        most(
            at.word("fields"),
            read.fields.len(),
            ViewFile::MOST_FIELDS,
            "properties",
            "name only what is shown",
        );
    }
    most(top.word("work"), view.work.len(), ViewFile::MOST_NAMES, "things to work out", elsewhere);
    most(top.word("show"), looks(&view.show), ViewFile::MOST_LOOKS, "looks", elsewhere);
    found
}

fn asked(asks: &[ViewAsk]) -> usize {
    asks.iter().map(|ask| 1 + asked(&ask.any)).sum()
}

/// How many looks these are, with those that stand in them.
pub(super) fn looks(shows: &[Show]) -> usize {
    shows.iter().map(|show| 1 + looks(&show.inner)).sum()
}

/// Whether the view takes this setting as a number of days, as in `{today-days}`.
pub(super) fn counts_days(view: &ViewFile, name: &str) -> bool {
    let mut texts = Vec::new();
    texts.extend(view.can_set.values().filter_map(|setting| words(setting.start.as_ref())));
    view.read.values().for_each(|read| of_asks(&read.only, &mut texts));
    of_looks(&view.show, &mut texts);
    let is_it = |piece: &Piece<'_>| matches!(piece, Piece::Slot(Slot::Today(Some(Days::Setting { name: days, .. })), _) if days == name);
    texts.into_iter().any(|text| pieces(text).is_ok_and(|pieces| pieces.iter().any(is_it)))
}

/// Whether a read looks at as many days as this setting says.
pub(super) fn counts_points(view: &ViewFile, name: &str) -> bool {
    let of = |text: String| pieces(&text).ok().and_then(|pieces| alone(&pieces));
    let mut all = view.read.values().filter_map(|read| of(read.over.as_ref()?.last.to_string()));
    all.any(|slot| slot == Slot::Name(name.to_owned()))
}

fn words(given: Option<&Given>) -> Option<&str> {
    if let Some(Given::Words(text)) = given { Some(text) } else { None }
}

fn of_asks<'a>(asks: &'a [ViewAsk], texts: &mut Vec<&'a str>) {
    for ask in asks {
        texts.extend(words(ask.value.as_ref()));
        of_asks(&ask.any, texts);
    }
}

fn of_looks<'a>(shows: &'a [Show], texts: &mut Vec<&'a str>) {
    for show in shows {
        texts.extend([&show.label, &show.value, &show.text].into_iter().flatten().map(String::as_str));
        texts.extend(words(show.of.as_ref()).into_iter().chain(words(show.mark.as_ref())));
        texts.extend(show.set.values().filter_map(|given| words(Some(given))));
        of_looks(&show.inner, texts);
    }
}
