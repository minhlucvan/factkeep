//! Making and changing kinds, taking a ready-made set, and beginning a page of a kind.

use factkeep_contract::{
    Artifact, Body, Collection, Face, Key, KindCheck, PageKind, Property, Sentence, TYPE_WORD, Version,
    beginning_of, is_type, type_at, type_name, views_of,
};
use factkeep_review::{
    FieldValue, SaidKind, fields, kind_in_words, kind_rule_problem, ready_sets, standard, with_face,
    with_field, word_for,
};
use factkeep_team::Error;
use factkeep_team::shapes::{
    ApproveRule, BeginPage, ChangeKind, ChangedKind, KindChange, Made, MakeKind, PageAt, Push, PutBackSet,
    PutSetBack, StaysKind, TakeSet, TookSet,
};
use pollster::block_on;

use super::{Kinds, no_kind, one};
use crate::api::reads::named::told;
use crate::caller::Caller;
use crate::editor::{TRIES, page, turned};
use crate::keys::random;
use crate::properties::{as_page, faster, kept, store};
use crate::refused::Refused;
use crate::routes::may_write;

/// The most letters of a name.
const MOST_NAME: usize = 100;

/// What stands at one address after a commit.
type Writing = (Key, Option<Version>, Artifact);

/// Writes all of these at once. `None` means that someone was faster.
pub(crate) fn write_all(caller: &Caller, all: Vec<Writing>) -> Result<Option<Vec<Version>>, Refused> {
    let made = |(key, saw, artifact): Writing| Made { key, saw, artifact: artifact.to_value() };
    let push = Push { artifacts: all.into_iter().map(made).collect(), ..Push::default() };
    match block_on(caller.workspace.team.push(&caller.who, &push)) {
        Err(Error::Conflict(_)) => Ok(None),
        Err(error) => Err(error.into()),
        Ok(pushed) => Ok(Some(pushed.written.iter().map(|one| one.version).collect())),
    }
}

fn text(title: &str, text: String) -> Artifact {
    Artifact {
        title: title.into(),
        body: Body::Markdown(text),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    }
}

/// The page of a kind with Factkeep as it is before somebody writes it.
pub(crate) fn standard_page(kind: &Key) -> Option<Artifact> {
    let one = standard().into_iter().find(|one| one.key == *kind)?;
    let look = Face { icon: Some(one.icon.into()), color: Some(one.color), ..Face::default() };
    let words = with_face(&format!("{}\n", one.about), &look, &|_| false).ok()?;
    Some(text(one.name, words))
}

/// The first address for a kind with this name that nobody has or had.
fn free(kinds: &Kinds, name: &str) -> Result<Key, Refused> {
    let word = word_for(name, |_| false).replace('_', "-");
    let is_name = !name.trim().is_empty() && type_at(&word).is_some();
    let word = if is_name { word } else { "kind".to_owned() };
    let all = std::iter::once(word.clone()).chain((2..).map(|number| format!("{word}-{number}")));
    let found = all.take(1000).filter_map(|word| type_at(&word)).find(|key| !kinds.is_taken(key));
    found.ok_or_else(|| Refused::invalid("there are too many kinds with this name: give it another one"))
}

fn one_line(name: &str) -> Result<String, Refused> {
    let name = name.trim();
    if name.chars().count() > MOST_NAME || name.chars().any(char::is_control) {
        return Err(Refused::invalid(format!(
            "the name of a kind is one line of at most {MOST_NAME} letters"
        )));
    }
    Ok(name.to_owned())
}

/// An id that was never used.
fn id() -> Result<String, Refused> {
    Ok(random()?[..12].to_owned())
}

fn sentence(words: &str) -> Result<Sentence, Refused> {
    let words = words.trim().trim_end_matches('.').trim_end().to_owned();
    Ok(Sentence { id: id()?, words, on: true, rule: None })
}

const NOT_READ: &str = "no kind can be read out of that. Say what it has, such as “A customer has an address and a \
                        next visit.” in English, or begin with an empty one";

/// Adds what a text says to a kind.
fn say(all: &mut Collection, said: SaidKind) -> Result<(), Refused> {
    for (name, kind) in said.has {
        let field = word_for(&name, |word| all.properties.iter().any(|one| one.has(word)));
        let name = Some(name).filter(|name| *name != field);
        all.properties.push(Property { id: id()?, name, field, kind: Some(kind), ..Property::default() });
    }
    for words in said.does {
        all.kind.does.push(sentence(&words)?);
    }
    Ok(())
}

pub(crate) fn make(caller: &Caller, ask: &MakeKind) -> Result<ChangedKind, Refused> {
    may_write(&caller.who)?;
    let mut name = one_line(&ask.name)?;
    for _ in 0..TRIES {
        let kinds = Kinds::all(caller)?;
        let mut all = Collection::default();
        let mut look = Face::default();
        if let Some(like) = &ask.like {
            if kinds.line(like).is_none() && standard_page(like).is_none() || !is_type(like) {
                return Err(no_kind(like));
            }
            all.properties = kinds.properties(like);
            // The pages that lead to the other kind do not lead to this one, so nothing of theirs can be added up here.
            all.properties.iter_mut().for_each(|one| one.from = None);
            // Who works with it and how it counts belongs to the other one.
            let does = kinds.collection(Some(like)).map(|one| one.kind.does.clone()).unwrap_or_default();
            all.kind.does = does.into_iter().map(|one| Sentence { rule: None, ..one }).collect();
            all.kind.checks =
                kinds.collection(Some(like)).map(|one| one.kind.checks.clone()).unwrap_or_default();
            look = Face { cover: None, picture: None, ..kinds.look(like) };
        }
        if !ask.say.trim().is_empty() {
            let said = kind_in_words(&ask.say).ok_or_else(|| Refused::invalid(NOT_READ))?;
            if name.is_empty() {
                name = one_line(said.name.as_deref().unwrap_or_default())?;
            }
            say(&mut all, said)?;
        }
        let key = free(&kinds, &name)?;
        if write_kind(caller, vec![(key.clone(), name.clone(), look, all)])? {
            return Ok(ChangedKind { kind: Some(one(caller, &key)?) });
        }
    }
    Err(Refused::busy("many people make kinds at this moment: try it again"))
}

/// Writes new kinds in one commit, each with its page and with what it has. Says no if one of them is there now.
fn write_kind(caller: &Caller, kinds: Vec<(Key, String, Face, Collection)>) -> Result<bool, Refused> {
    let mut all = Vec::new();
    for (key, name, look, collection) in kinds {
        let words =
            with_face("", &look, &|_| false).map_err(|problem| Refused::invalid(problem.to_string()))?;
        let (beside, _) = as_page(Some(&key), collection)?;
        all.push((key.clone(), None, text(&name, words)));
        all.push((views_of(Some(&key)), None, beside));
    }
    Ok(write_all(caller, all)?.is_some())
}

pub(crate) fn change(caller: &Caller, ask: &ChangeKind) -> Result<ChangedKind, Refused> {
    may_write(&caller.who)?;
    let ChangeKind { key, saw, what } = ask;
    // Nothing here asks which pages have the kind.
    let kinds = Kinds::above(caller, key)?;
    if !is_type(key) || kinds.line(key).is_none() && standard_page(key).is_none() {
        return Err(no_kind(key));
    }
    // Where a card stands fits any version, and changes nothing that anyone counts.
    let is_free = matches!(what, KindChange::At(..));
    for _ in 0..TRIES {
        let kept = kept(caller, Some(key))?;
        kept.may_change(if is_free { kept.saw } else { *saw })?;
        let mut after = kept.now.clone();
        with(&mut after, key, what, &kinds)?;
        if let KindChange::Check { .. } = what {
            settle_checks(caller, key, &kept.now, &mut after)?;
        }
        if after == kept.now {
            break;
        }
        if store(caller, Some(key), kept.saw, after)?.is_some() {
            break;
        }
        if !is_free {
            return Err(faster());
        }
    }
    let kind = if is_free { None } else { Some(one(caller, key)?) };
    Ok(ChangedKind { kind })
}

/// Reads the formulas of the checks, so that they name ids. All kinds are asked for it, because a check must not stand on
/// another kind.
fn settle_checks(
    caller: &Caller,
    kind: &Key,
    before: &Collection,
    after: &mut Collection,
) -> Result<(), Refused> {
    let kinds = Kinds::all(caller)?;
    let whole = |one: &Collection| Collection {
        properties: kinds.of_kind(Some(kind), &one.properties),
        ..one.clone()
    };
    let mut settled = whole(after);
    kinds.settle(kind, &whole(before), &mut settled)?;
    after.kind.checks = settled.kind.checks;
    Ok(())
}

fn with(all: &mut Collection, key: &Key, what: &KindChange, kinds: &Kinds) -> Result<(), Refused> {
    let PageKind { does, works, at, checks, .. } = &mut all.kind;
    let find = |does: &mut Vec<Sentence>, id: &str| {
        let help = "this kind has no such sentence, or Factkeep itself does it and it has no switch: look at it again";
        does.iter().position(|one| one.id == id).ok_or_else(|| Refused::not_found(help))
    };
    match what {
        KindChange::Say(words) => {
            if !all.properties.is_empty() {
                let help = "this kind has things already: add one more, or make a new kind from the sentence";
                return Err(Refused::invalid(help));
            }
            say(all, kind_in_words(words).ok_or_else(|| Refused::invalid(NOT_READ))?)?;
        }
        KindChange::Does(words) => does.push(sentence(words)?),
        KindChange::Switch { id, on } => {
            let at = find(does, id)?;
            does[at].on = *on;
        }
        KindChange::Rule { id, rule } => {
            let at = find(does, id)?;
            // What it names must be there, or people would say yes to something that never happens.
            if let Some(problem) = kind_rule_problem(rule, &kinds.of_kind(Some(key), &all.properties)) {
                return Err(Refused::invalid(problem));
            }
            does[at].rule = Some(rule.clone());
        }
        KindChange::TakeSentence { id } => {
            let at = find(does, id)?;
            does.remove(at);
        }
        KindChange::Check { id: named, words, holds } => {
            let words = words.trim().to_owned();
            let holds = holds.trim().to_owned();
            match named {
                Some(named) => {
                    let at = find_check(checks, named)?;
                    checks[at] = KindCheck { id: named.clone(), words, holds };
                }
                None => checks.push(KindCheck { id: id()?, words, holds }),
            }
        }
        KindChange::TakeCheck { id } => {
            let at = find_check(checks, id)?;
            checks.remove(at);
        }
        KindChange::Works(who) => {
            if kinds.line(who).is_none() {
                let help = format!("there is no agent and no mandate `{who}`: look for its name in the list");
                return Err(Refused::not_found(help));
            }
            if !works.contains(who) {
                works.push(who.clone());
            }
        }
        KindChange::TakeWorks(who) => works.retain(|one| one != who),
        KindChange::At(left, top) => *at = Some((*left, *top)),
    }
    Ok(())
}

fn find_check(checks: &[KindCheck], id: &str) -> Result<usize, Refused> {
    let found = checks.iter().position(|one| one.id == id);
    found.ok_or_else(|| Refused::not_found("this kind has no such check: look at it again"))
}

/// Says yes to a check.
pub(crate) fn approve_check(caller: &Caller, ask: &ApproveRule) -> Result<ChangedKind, Refused> {
    if !is_type(&ask.key) || !caller.may_see(&ask.key) {
        return Err(no_kind(&ask.key));
    }
    block_on(caller.workspace.team.approve_check(&caller.who, ask))?;
    Ok(ChangedKind { kind: Some(one(caller, &ask.key)?) })
}

/// Says yes to the rule of a sentence.
pub(crate) fn approve_rule(caller: &Caller, ask: &ApproveRule) -> Result<ChangedKind, Refused> {
    if !is_type(&ask.key) || !caller.may_see(&ask.key) {
        return Err(no_kind(&ask.key));
    }
    block_on(caller.workspace.team.approve_rule(&caller.who, ask))?;
    Ok(ChangedKind { kind: Some(one(caller, &ask.key)?) })
}

pub(crate) fn take_set(caller: &Caller, ask: &TakeSet) -> Result<TookSet, Refused> {
    may_write(&caller.who)?;
    let sets = ready_sets();
    let set = sets.iter().find(|set| set.name == ask.name).ok_or_else(|| {
        let names: Vec<&str> = sets.iter().map(|set| set.name).collect();
        Refused::not_found(format!("there is no such set: there are {}", names.join(", ")))
    })?;
    for _ in 0..TRIES {
        let kinds = Kinds::all(caller)?;
        let (there, new): (Vec<_>, Vec<_>) = set.kinds.iter().partition(|one| kinds.is_taken(&one.key));
        let mut made = Vec::new();
        for one in &new {
            let does = one.does.iter().map(|words| sentence(words)).collect::<Result<_, _>>()?;
            let kind = PageKind { does, set: Some(set.name.into()), ..PageKind::default() };
            let all = Collection { properties: one.has.clone(), kind, ..Collection::default() };
            let look = Face { icon: Some(one.icon.into()), color: Some(one.color), ..Face::default() };
            made.push((one.key.clone(), one.name.to_owned(), look, all));
        }
        if made.is_empty() || write_kind(caller, made)? {
            let keys =
                |all: Vec<&factkeep_review::ReadyKind>| all.iter().map(|one| one.key.clone()).collect();
            return Ok(TookSet { made: keys(new), there: keys(there) });
        }
    }
    Err(Refused::busy("many people make kinds at this moment: try it again"))
}

/// Puts the kinds of a set into the trash that are still as they came, and that nobody used.
pub(crate) fn put_back(caller: &Caller, ask: &PutBackSet) -> Result<PutSetBack, Refused> {
    may_write(&caller.who)?;
    let kinds = Kinds::all(caller)?;
    let (mut gone, mut stay) = (Vec::new(), Vec::new());
    for key in &ask.made {
        let pages = kinds.pages(key).len();
        let is_of_set = kinds.collection(Some(key)).is_some_and(|one| one.kind.set.is_some());
        let first = Some(Version(1));
        let why = match kinds.line(key) {
            None => "It is not there any more".to_owned(),
            Some(_) if !is_of_set => "It came with no set".to_owned(),
            Some(_) if pages == 1 => "It has 1 page".to_owned(),
            Some(_) if pages > 1 => format!("It has {pages} pages"),
            Some(_) if kinds.gives(key) => "A place gives it to its pages".to_owned(),
            Some(line) if Some(line.version) != first || kinds.beside(key) != first => {
                "Somebody changed it".to_owned()
            }
            Some(line) => {
                if !turned(caller, key, line.version, true)?.waits {
                    gone.push(key.clone());
                    continue;
                }
                "A person approved it, and one who may approve is asked in Today".to_owned()
            }
        };
        stay.push(StaysKind { key: key.clone(), why });
    }
    Ok(PutSetBack { gone, stay })
}

/// Begins a page with the text and the sign of its kind.
pub(crate) fn begin(caller: &Caller, ask: &BeginPage) -> Result<PageAt, Refused> {
    may_write(&caller.who)?;
    let BeginPage { key, title, kind } = ask;
    let kinds = Kinds::above(caller, key)?;
    let unwritten = |problem: factkeep_review::Unwritten| Refused::invalid(problem.to_string());
    if !is_type(kind) || kinds.line(kind).is_none() && standard_page(kind).is_none() {
        return Err(no_kind(kind));
    }
    let begins =
        beginning_of(kind).and_then(|at| crate::collection::newest(caller, &at).transpose()).transpose()?;
    let stored =
        begins.as_ref().map(page).transpose()?.filter(|(page, _)| !page.trashed).map(|(_, text)| text);
    let with_factkeep =
        || standard().into_iter().find(|one| one.key == *kind).map(|one| one.begins.to_owned());
    let mut words = stored.or_else(with_factkeep).unwrap_or_default();
    let has_look = fields(&words).iter().any(|field| field.name == Face::ICON);
    let look = kinds.look(kind);
    if !has_look && look.icon.is_some() {
        words =
            with_face(&words, &Face { cover: None, picture: None, ..look }, &|_| false).map_err(unwritten)?;
    }
    let is_given = kinds.kind(key, &[]).is_some_and(|has| has.kind.at == *kind);
    if !is_given {
        let word = FieldValue::One(type_name(kind).unwrap_or_default().into());
        words = with_field(&words, TYPE_WORD, &word).map_err(unwritten)?;
    }
    let artifact = text(title.as_deref().unwrap_or_default(), words);
    let written = write_all(caller, vec![(key.clone(), None, artifact)])?;
    let version = written.and_then(|all| all.first().copied()).ok_or_else(|| {
        let help = format!("there is already a page `{key}`: open it, or choose another name");
        Refused::new(axum::http::StatusCode::CONFLICT, "exists", help)
    })?;
    Ok(told(caller, key.clone(), version))
}

/// The commit of what stands beside a place. The first change of a kind with Factkeep writes its page too.
pub(crate) fn with_page(
    caller: &Caller,
    place: Option<&Key>,
    saw: Option<Version>,
    beside: Artifact,
) -> Result<Option<Version>, Refused> {
    let mut all = vec![(views_of(place), saw, beside)];
    if let Some((kind, page)) = place.and_then(|kind| Some((kind, standard_page(kind)?)))
        && crate::collection::newest(caller, kind)?.is_none()
    {
        all.push((kind.clone(), None, page));
    }
    Ok(write_all(caller, all)?.and_then(|all| all.first().copied()))
}
