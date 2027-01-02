//! Pages made from a canvas: an ordinary page that pins the canvas version, approval, and tasks from it.
//!
//! The page is a Markdown artifact like any other. Its fact rests on the canvas version, its source part lists the
//! element IDs it used, and no citation claims a canvas element. Approval is the ordinary artifact review, and tasks
//! are ordinary tasks that name the page and the canvas at their pinned versions.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, Body, Canvas, CanvasElement, CanvasKind, Dependency, Input, Key, Record, Review, Store, Version,
};

use crate::asking::is_agent;
use crate::reviewing::{approved_version, is_approved, yes_to};
use crate::shapes::{
    ApproveCanvasPage, ApprovedPage, Assign, BoardLine, CanvasPageLink, CanvasPageShown, CanvasPageView,
    CreateCanvasTasks, Judge, Made, NewCanvasPage, NewTask, PageAt, Push, Role, UpdateCanvasPage, Who,
};
use crate::team::{ROUNDS, Team};
use crate::{Error, Moved};

/// The source part of a page made from a canvas, as it stands in its Markdown.
const SOURCES: &str = "## Sources";
/// The tasks part that shows the tasks of the page in its own text.
const TASKS_PART: &str = "[Tasks](# \"part: tasks; whole\")";

impl<S: Store> Team<S> {
    /// Makes an ordinary page from a canvas. The page rests on the canvas version and lists the element IDs it used.
    /// Needs `work`.
    pub async fn new_canvas_page(&self, who: &Who, ask: &NewCanvasPage) -> Result<CanvasPageShown, Error> {
        self.may_work(who, "making a page from a canvas").await?;
        self.refresh().await?;
        let existing = self.history(std::slice::from_ref(&ask.page.key)).await?.pop().unwrap_or_default();
        if existing.last().is_some_and(|record| record.now() == &ask.page.key) {
            return Err(Error::Invalid(format!(
                "`{}` is there already: choose another name for the page",
                ask.page.key
            )));
        }
        let (canvas, canvas_title) = self.canvas_at(who, &ask.canvas).await?;
        let selected = select_elements(&canvas, &ask.elements)?;
        let chosen: Vec<&CanvasElement> =
            canvas.elements.iter().filter(|one| selected.contains(&one.id)).collect();
        let title =
            ask.page.title.as_deref().map(str::trim).filter(|one| !one.is_empty()).unwrap_or(&canvas_title);
        let main = match &ask.page.text {
            Some(text) => text.clone(),
            None => generated(ask.page.view, &chosen),
        };
        let body = composed(&main, ask.page.view, &canvas_title, &ask.canvas, &selected);
        let artifact = Artifact {
            title: title.to_owned(),
            body: Body::Markdown(body),
            cites: Vec::new(),
            from_file: None,
            trashed: false,
            asks: None,
        };
        let rests_on = BTreeMap::from([(
            ask.page.key.clone(),
            vec![Input { key: ask.canvas.key.clone(), version: Some(ask.canvas.version), newest: false }],
        )]);
        let push = Push {
            artifacts: vec![Made { key: ask.page.key.clone(), saw: None, artifact: artifact.to_value() }],
            rests_on,
            ..Push::default()
        };
        self.push(who, &push).await?;
        self.canvas_page_shown(who, &ask.page.key, None).await?.ok_or_else(|| {
            Error::Invalid(format!("`{}` was not written as a page from the canvas", ask.page.key))
        })
    }

    /// Brings a page made from a canvas up to a newer version of it. Makes a new page version; the old one stays.
    /// Needs `work`.
    pub async fn update_canvas_page(
        &self,
        who: &Who,
        ask: &UpdateCanvasPage,
    ) -> Result<CanvasPageShown, Error> {
        self.may_work(who, "updating a page from a canvas").await?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let (record, _versions) = self.page_at(&ask.page).await?;
            let pin = self.canvas_pin(&record).await?.ok_or_else(|| {
                Error::Invalid(format!(
                    "`{}` is no page made from a canvas: it does not rest on one",
                    ask.page.key
                ))
            })?;
            if pin.key != ask.canvas.key {
                return Err(Error::Invalid(format!(
                    "`{}` comes from `{}`, and not from `{}`: update it from its own canvas",
                    ask.page.key, pin.key, ask.canvas.key
                )));
            }
            let (canvas, canvas_title) = self.canvas_at(who, &ask.canvas).await?;
            let artifact = Artifact::read(&record.fact)
                .and_then(Result::ok)
                .ok_or_else(|| Error::Invalid(format!("`{}` is no page", ask.page.key)))?;
            let old_body = match artifact.body {
                Body::Markdown(text) => text,
                _ => String::new(),
            };
            let (old_elements, view) = source_in_text(&old_body);
            let selected = if ask.elements.is_empty() {
                let present: BTreeSet<&str> = canvas.elements.iter().map(|one| one.id.as_str()).collect();
                let kept: Vec<String> =
                    old_elements.into_iter().filter(|one| present.contains(one.as_str())).collect();
                kept
            } else {
                select_elements(&canvas, &ask.elements)?
            };
            let title =
                ask.title.as_deref().map(str::trim).filter(|one| !one.is_empty()).unwrap_or(&artifact.title);
            let main = match &ask.text {
                Some(text) => text.clone(),
                None => old_body.clone(),
            };
            let body = composed(&main, view, &canvas_title, &ask.canvas, &selected);
            let next = Artifact {
                title: title.to_owned(),
                body: Body::Markdown(body),
                cites: Vec::new(),
                from_file: None,
                trashed: false,
                asks: None,
            };
            let rests_on = BTreeMap::from([(
                ask.page.key.clone(),
                vec![Input { key: ask.canvas.key.clone(), version: Some(ask.canvas.version), newest: false }],
            )]);
            let push = Push {
                artifacts: vec![Made {
                    key: ask.page.key.clone(),
                    saw: Some(ask.page.version),
                    artifact: next.to_value(),
                }],
                rests_on,
                ..Push::default()
            };
            if self.push(who, &push).await?.written.is_empty() {
                continue;
            }
            return self.canvas_page_shown(who, &ask.page.key, None).await?.ok_or_else(|| {
                Error::Invalid(format!("`{}` was not written as a page from the canvas", ask.page.key))
            });
        }
        Err(Error::Busy)
    }

    /// A person approves a page made from a canvas, at its newest version. Needs `approve`, and a person.
    pub async fn approve_canvas_page(
        &self,
        who: &Who,
        ask: &ApproveCanvasPage,
    ) -> Result<CanvasPageShown, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "approving a page made from a canvas",
            });
        }
        self.may(who, Role::Approve, "approving a page made from a canvas")?;
        self.refresh().await?;
        let (record, _) = self.page_at(&ask.page).await?;
        if self.canvas_pin(&record).await?.is_none() {
            return Err(Error::Invalid(format!(
                "`{}` is no page made from a canvas: it does not rest on one",
                ask.page.key
            )));
        }
        let judge = Judge {
            key: ask.page.key.clone(),
            saw: ask.page.version,
            act: factkeep_contract::Act::Approve,
            text: ask.text.clone(),
            at: None,
            unmoved: ask.moved.clone(),
            place: None,
            leave: false,
        };
        self.review(who, &judge).await?;
        self.canvas_page_shown(who, &ask.page.key, Some(ask.page.version))
            .await?
            .ok_or_else(|| Error::NotFound(ask.page.key.clone()))
    }

    /// Creates ordinary tasks from a page made from a canvas that a person approved at its newest version. Needs
    /// `work`, and a person. Each task names the page and the canvas at their pinned versions and stands on the page.
    pub async fn create_canvas_tasks(
        &self,
        who: &Who,
        ask: &CreateCanvasTasks,
    ) -> Result<CanvasPageShown, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "creating tasks from a page made from a canvas",
            });
        }
        self.may_work(who, "creating tasks from a page").await?;
        self.refresh().await?;
        let (record, versions) = self.page_at(&ask.page).await?;
        let pin = self.canvas_pin(&record).await?.ok_or_else(|| {
            Error::Invalid(format!(
                "`{}` is no page made from a canvas: it does not rest on one",
                ask.page.key
            ))
        })?;
        let decisions = self.history(&[Review::decision_key(&ask.page.key)]).await?.pop().unwrap_or_default();
        if !is_approved(ask.page.version, &versions, &decisions) {
            return Err(Error::Invalid(format!(
                "`{}` at version {} is not approved by a person: ask one to approve it before making tasks from it",
                ask.page.key, ask.page.version.0
            )));
        }
        if ask.tasks.is_empty() {
            return Err(Error::Invalid("say which tasks to make from the page".into()));
        }
        let mut tasks: Vec<NewTask> = ask.tasks.clone();
        for task in &mut tasks {
            task.page = Some(ask.page.key.clone());
            if task.scope.is_none() {
                task.scope = Some(ask.page.key.clone());
            }
            let mut inputs = vec![
                Input { key: ask.page.key.clone(), version: Some(ask.page.version), newest: false },
                Input { key: pin.key.clone(), version: Some(pin.version), newest: false },
            ];
            for one in std::mem::take(&mut task.inputs) {
                if !inputs.iter().any(|known| known.key == one.key) {
                    inputs.push(one);
                }
            }
            task.inputs = inputs;
        }
        self.assign(who, &Assign { tasks, from: None }).await?;
        self.canvas_page_shown(who, &ask.page.key, Some(ask.page.version))
            .await?
            .ok_or_else(|| Error::NotFound(ask.page.key.clone()))
    }

    /// What a page made from a canvas says of where it comes from, the canvas pin, its approval and its tasks, as a
    /// reader may see them. `None` for a page that does not come from a canvas. Needs `read`.
    pub async fn canvas_page_shown(
        &self,
        who: &Who,
        key: &Key,
        version: Option<Version>,
    ) -> Result<Option<CanvasPageShown>, Error> {
        self.may(who, Role::Read, "reading a page made from a canvas")?;
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let Some(record) = page_record(&versions, version) else { return Ok(None) };
        if record.id.as_ref().is_some_and(|id| !self.reads_page(who, id)) {
            return Ok(None);
        }
        let Some(pin) = self.canvas_pin(record).await? else { return Ok(None) };
        let Some(Ok(artifact)) = Artifact::read(&record.fact) else { return Ok(None) };
        let (elements, view) = source_of(&artifact);
        let canvas_newest = self.canvas_newest(who, &pin.key).await?;
        let stale = canvas_newest.is_some_and(|newest| newest != pin.version);
        let approved = self.approved_of(key, &versions).await?;
        let tasks = self.tasks_naming(who, key, &[]);
        Ok(Some(CanvasPageShown {
            page: PageAt { id: record.id.clone(), key: key.clone(), version: record.version },
            canvas: pin,
            elements,
            view,
            stale,
            canvas_newest,
            approved,
            tasks,
        }))
    }

    /// The pages that rest on a canvas, as the canvas links to them.
    pub(crate) async fn canvas_pages(
        &self,
        who: &Who,
        canvas_key: &Key,
        canvas_newest: Option<Version>,
    ) -> Vec<CanvasPageLink> {
        let resting = self.index().resting_on(canvas_key);
        let mut links = Vec::new();
        for page in resting {
            let Ok(Some(shown)) = self.canvas_page_shown(who, &page, None).await else { continue };
            let Ok(mut histories) = self.history(std::slice::from_ref(&page)).await else { continue };
            let versions = histories.pop().unwrap_or_default();
            let Some(record) = versions.last() else { continue };
            let Some(Ok(artifact)) = Artifact::read(&record.fact) else { continue };
            let stale = canvas_newest.is_some_and(|newest| newest != shown.canvas.version);
            links.push(CanvasPageLink {
                key: page,
                id: record.id.clone(),
                version: record.version,
                title: artifact.title,
                canvas_version: shown.canvas.version,
                elements: shown.elements,
                view: shown.view,
                stale,
                approved: shown.approved,
                trashed: artifact.trashed,
            });
        }
        links.sort_by(|one, two| one.key.cmp(&two.key));
        links
    }

    /// The tasks that name a canvas in their inputs or that a card on it names, at any stage, the newest first.
    pub(crate) fn tasks_on_canvas(&self, who: &Who, canvas: &Key, body: &Canvas) -> Vec<BoardLine> {
        let cards: Vec<Key> = body
            .elements
            .iter()
            .filter_map(|element| match &element.kind {
                CanvasKind::Card { key, .. } => Some(key.clone()),
                _ => None,
            })
            .collect();
        self.tasks_naming(who, canvas, &cards)
    }

    /// The tasks that name this key in an input or stand on it, plus any named keys that are tasks, the newest first.
    fn tasks_naming(&self, who: &Who, key: &Key, extra: &[Key]) -> Vec<BoardLine> {
        let now = self.now();
        let index = self.index();
        let mut keys: BTreeSet<Key> = index.tasks_naming(key).map(|(task, _)| task.clone()).collect();
        keys.extend(extra.iter().cloned());
        let mut lines: Vec<BoardLine> = keys
            .into_iter()
            .filter_map(|task| {
                let entry = index.entry(&task)?;
                if !self.sees(who, &index, entry) {
                    return None;
                }
                index.line(&task, now)
            })
            .collect();
        lines.sort_by_key(|line| Reverse((line.line.changed_at, line.line.key.clone())));
        lines
    }

    /// The page record at this version, which must be the newest, and all versions of the page.
    async fn page_at(&self, page: &Dependency) -> Result<(Record, Vec<Record>), Error> {
        let versions = self.history(std::slice::from_ref(&page.key)).await?.pop().unwrap_or_default();
        let Some(record) = versions.iter().find(|record| record.version == page.version).cloned() else {
            return Err(Error::NotFound(page.key.clone()));
        };
        if let Some(newest) = versions.last().filter(|newest| newest.version != page.version) {
            return Err(Error::Conflict(vec![Moved {
                key: page.key.clone(),
                saw: Some(page.version),
                now: Some(newest.version),
            }]));
        }
        Ok((record, versions))
    }

    /// The canvas record at this version, which this reader may read, and its title.
    async fn canvas_at(&self, who: &Who, canvas: &Dependency) -> Result<(Canvas, String), Error> {
        let versions = self.history(std::slice::from_ref(&canvas.key)).await?.pop().unwrap_or_default();
        let record = versions
            .iter()
            .find(|record| record.version == canvas.version)
            .ok_or_else(|| Error::NotFound(canvas.key.clone()))?;
        if record.id.as_ref().is_some_and(|id| !self.reads_page(who, id)) {
            return Err(Error::NotFound(canvas.key.clone()));
        }
        let artifact = Artifact::read(&record.fact)
            .ok_or_else(|| Error::NotFound(canvas.key.clone()))?
            .map_err(|problem| Error::Invalid(format!("`{}` cannot be read: {problem}", canvas.key)))?;
        let Body::Canvas(body) = artifact.body else {
            return Err(Error::Invalid(format!(
                "`{}` is no canvas: only a canvas makes a page this way",
                canvas.key
            )));
        };
        Ok((body, artifact.title))
    }

    /// The canvas version that a page rests on, if it rests on one.
    async fn canvas_pin(&self, record: &Record) -> Result<Option<Dependency>, Error> {
        for link in &record.fact.rests_on {
            let versions = self.history(std::slice::from_ref(&link.key)).await?.pop().unwrap_or_default();
            let Some(found) = versions.iter().find(|one| one.version == link.version) else { continue };
            let Some(Ok(artifact)) = Artifact::read(&found.fact) else { continue };
            if matches!(artifact.body, Body::Canvas(_)) {
                return Ok(Some(Dependency::new(link.key.clone(), link.version)));
            }
        }
        Ok(None)
    }

    /// Whether the newest version of this key is a page made from a canvas.
    pub(crate) async fn is_canvas_page(&self, key: &Key) -> Result<bool, Error> {
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let Some(newest) = versions.last() else { return Ok(false) };
        Ok(self.canvas_pin(newest).await?.is_some())
    }

    /// The newest version of a canvas that this reader may read.
    async fn canvas_newest(&self, who: &Who, key: &Key) -> Result<Option<Version>, Error> {
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        Ok(versions
            .last()
            .filter(|record| record.id.as_ref().is_none_or(|id| self.reads_page(who, id)))
            .map(|record| record.version))
    }

    /// The last version of a page that a person approved, with who and when.
    async fn approved_of(&self, key: &Key, versions: &[Record]) -> Result<Option<ApprovedPage>, Error> {
        let decisions = self.history(&[Review::decision_key(key)]).await?.pop().unwrap_or_default();
        let Some(version) = approved_version(versions, &decisions) else { return Ok(None) };
        let Some(decision) = yes_to(version, versions, &decisions) else { return Ok(None) };
        Ok(Some(ApprovedPage {
            version,
            by: decision.by.person.clone().unwrap_or_default(),
            at: Some(decision.recorded_at),
        }))
    }
}

/// The page record at this version, or the newest without one.
fn page_record(versions: &[Record], version: Option<Version>) -> Option<&Record> {
    match version {
        Some(version) => versions.iter().find(|record| record.version == version),
        None => versions.last(),
    }
}

/// The IDs that a selection uses: the chosen elements and frames, their frames, and what a chosen frame holds.
fn select_elements(canvas: &Canvas, requested: &[String]) -> Result<Vec<String>, Error> {
    let by_id: BTreeMap<&str, &CanvasElement> =
        canvas.elements.iter().map(|one| (one.id.as_str(), one)).collect();
    for chosen in requested {
        if !by_id.contains_key(chosen.as_str()) {
            return Err(Error::Invalid(format!(
                "`{chosen}` is not an element or frame of the canvas: read the canvas first"
            )));
        }
    }
    let requested: BTreeSet<&str> = requested.iter().map(String::as_str).collect();
    let mut chosen: BTreeSet<String> = BTreeSet::new();
    if requested.is_empty() {
        chosen.extend(canvas.elements.iter().map(|one| one.id.clone()));
    } else {
        for element in &canvas.elements {
            let mut seen = BTreeSet::new();
            let mut at = Some(element.id.as_str());
            while let Some(now) = at {
                if !seen.insert(now) {
                    break;
                }
                if requested.contains(now) {
                    chosen.insert(element.id.clone());
                    break;
                }
                at = by_id.get(now).and_then(|one| one.frame.as_deref());
            }
        }
        let held: Vec<String> = chosen.iter().cloned().collect();
        for one in held {
            let mut seen = BTreeSet::new();
            let mut at = by_id.get(one.as_str()).and_then(|element| element.frame.as_deref());
            while let Some(now) = at {
                if !seen.insert(now) {
                    break;
                }
                chosen.insert(now.to_owned());
                at = by_id.get(now).and_then(|element| element.frame.as_deref());
            }
        }
    }
    Ok(canvas.elements.iter().filter(|one| chosen.contains(&one.id)).map(|one| one.id.clone()).collect())
}

/// The words of one element, if it has any.
fn words_of(element: &CanvasElement) -> Option<String> {
    let words = match &element.kind {
        CanvasKind::Text { text } | CanvasKind::Sticky { text } => text.clone(),
        CanvasKind::Shape { text, .. } => text.clone(),
        CanvasKind::Connector { text, .. } => text.clone(),
        CanvasKind::Frame { title } => title.clone(),
        CanvasKind::Card { key, version } => match version {
            Some(version) => format!("{key} at version {}", version.0),
            None => key.to_string(),
        },
        CanvasKind::Ink { .. } => String::new(),
    };
    let words = words.trim();
    (!words.is_empty()).then(|| words.to_owned())
}

/// The main text of a template page for this view, from the chosen elements.
fn generated(view: CanvasPageView, elements: &[&CanvasElement]) -> String {
    let frames: Vec<String> = elements
        .iter()
        .filter(|one| matches!(one.kind, CanvasKind::Frame { .. }))
        .filter_map(|one| words_of(one))
        .collect();
    let texts: Vec<String> = elements
        .iter()
        .filter(|one| !matches!(one.kind, CanvasKind::Frame { .. }))
        .filter_map(|one| words_of(one))
        .collect();
    let all = || texts.iter().chain(&frames);
    let bullets =
        |items: Vec<&String>| -> String { items.into_iter().map(|one| format!("- {one}\n")).collect() };
    match view {
        CanvasPageView::Plan => {
            let goal = texts.first().cloned().unwrap_or_default();
            let rest: Vec<&String> = texts.iter().skip(1).collect();
            let questions: Vec<&String> =
                rest.iter().copied().filter(|one| one.ends_with('?') || one.ends_with('?')).collect();
            let known: Vec<&String> = rest.iter().copied().filter(|one| !questions.contains(one)).collect();
            format!(
                "## Goal\n\n{goal}\n\n## What we know\n\n{}## Approach\n\n{}## Open questions\n\n{}",
                bullets(known),
                bullets(frames.iter().collect()),
                bullets(questions),
            )
        }
        CanvasPageView::Summary => format!("## Summary\n\n{}", bullets(all().collect())),
        CanvasPageView::Decision => {
            let decided = texts.first().cloned().unwrap_or_default();
            let why: Vec<&String> = texts.iter().skip(1).collect();
            format!(
                "## What we decided\n\n{decided}\n\n## Why\n\n{}## What would change our mind\n\n",
                bullets(why)
            )
        }
        CanvasPageView::Brief => format!("## Brief\n\n{}", bullets(all().collect())),
        CanvasPageView::Free => bullets(all().collect()),
    }
}

/// The page text with the generated tail: its main text, the source part, the tasks part and the human check.
fn composed(
    main: &str,
    view: CanvasPageView,
    canvas_title: &str,
    canvas: &Dependency,
    elements: &[String],
) -> String {
    let mut body = strip_tail(main);
    if !body.is_empty() {
        body.push_str("\n\n");
    }
    body.push_str(SOURCES);
    body.push_str("\n\n");
    body.push_str(&format!(
        "From the canvas [{canvas_title}](/w/{}?v={}) at version {}.\n",
        canvas.key, canvas.version.0, canvas.version.0
    ));
    let used = if elements.is_empty() { "the whole canvas".to_owned() } else { elements.join(", ") };
    body.push_str(&format!("Elements used: {used}.\n"));
    body.push_str(&format!("Page view: {}.\n", view.word()));
    body.push_str("\n## Tasks\n\n");
    body.push_str(TASKS_PART);
    body.push('\n');
    if view == CanvasPageView::Plan {
        body.push_str("\n## Human check\n\nA person approves this page before tasks are made from it.\n");
    }
    body.trim_end().to_owned() + "\n"
}

/// The page text without the generated sections: sources, tasks and the human check. Everything else stays.
fn strip_tail(text: &str) -> String {
    let mut kept = Vec::new();
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") {
            let name = trimmed.trim_start_matches("## ").trim();
            skipping = matches!(name, "Sources" | "Tasks" | "Human check");
        }
        if !skipping {
            kept.push(line);
        }
    }
    kept.join("\n").trim().to_owned()
}

/// The element IDs and view from the source part of a page, or nothing if it has none.
fn source_in_text(text: &str) -> (Vec<String>, CanvasPageView) {
    let mut elements = Vec::new();
    let mut view = CanvasPageView::Free;
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == SOURCES {
            inside = true;
            continue;
        }
        if inside && trimmed.starts_with("## ") {
            break;
        }
        if !inside {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("Elements used:") {
            let rest = rest.trim().trim_end_matches('.').trim();
            elements = rest
                .split(',')
                .map(|one| one.trim().trim_matches('`').to_owned())
                .filter(|one| !one.is_empty() && one != "the whole canvas")
                .collect();
        } else if let Some(rest) = trimmed.strip_prefix("Page view:")
            && let Some(found) = CanvasPageView::of(rest.trim().trim_end_matches('.'))
        {
            view = found;
        }
    }
    (elements, view)
}

/// The element IDs and view of a page from its artifact.
fn source_of(artifact: &Artifact) -> (Vec<String>, CanvasPageView) {
    match &artifact.body {
        Body::Markdown(text) => source_in_text(text),
        _ => (Vec::new(), CanvasPageView::Free),
    }
}
