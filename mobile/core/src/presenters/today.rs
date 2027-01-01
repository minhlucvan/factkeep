//! Today presenter: the fixture/live Today screen as a UiTree.
//!
//! Copy and order follow the current shell Today (Swift TodayScreen / Android
//! TodayScreen): greeting + date, day strip, Waiting for you, Your day (with the live-only
//! All tasks row), Went without you, and the footnote from demo.note. Fixture has no tool
//! row; a ready live state adds Search, Journal, Graph, Members, Trust.

use serde_json::json;

use crate::app::{AppState, Item, News, Task};
use crate::headless::*;

use super::{finish, heading_node, live_ready, spoken, tabbar_for, text_node, ICON_INFO, ICON_SUN, PresentContext};

/// Builds the Today tree. Pure: same state + context -> same JSON.
pub fn present_today(state: &AppState, ctx: &PresentContext) -> UiTree {
    let mut tree = UiTree::new("today", "Today", Vec::new());
    if let Some(live) = &ctx.live {
        tree.banner = super::banner_for(live, ctx.busy);
    }
    if live_ready(ctx) {
        tree.tools = tools(ctx.busy);
    }

    let mut body: Vec<UiNode> = Vec::new();
    body.push(heading_node("today.greeting", "greeting", &state.greeting, Some(ICON_SUN)));
    body.push(text_node("today.date", "date", &state.date_label, Some("soft")));
    body.push(day_strip(state));

    // Waiting for you.
    if state.waiting.is_empty() {
        body.push(section(
            "today.waiting",
            "Nothing waits for you",
            None,
            vec![card(
                "today.waiting.empty",
                vec![text_node("today.waiting.empty.text", "summary", "Your agents ask when they need you.", Some("soft"))],
            )],
        ));
    } else {
        let rows: Vec<UiNode> = state.waiting.iter().map(|item| waiting_row(item, ctx.busy)).collect();
        body.push(section(
            "today.waiting",
            "Waiting for you",
            Some(state.waiting.len() as u64),
            vec![card("today.waiting.card", with_dividers("today.waiting", rows))],
        ));
    }

    // Your day.
    let mut day_body: Vec<UiNode> = Vec::new();
    if state.tasks.is_empty() {
        day_body.push(text_node("today.tasks.empty", "summary", "Nothing planned for this week.", Some("soft")));
    } else {
        for (at, task) in state.tasks.iter().enumerate() {
            if at > 0 {
                day_body.push(divider(&format!("today.tasks.divider[{at}]")));
            }
            day_body.push(task_row(state, task, ctx.busy));
        }
    }
    if live_ready(ctx) {
        day_body.push(divider("today.tasks.divider.allTasks"));
        day_body.push(all_tasks_row(ctx.busy));
    }
    body.push(section("today.tasks", "Your day", None, vec![card("today.tasks.card", day_body)]));

    // Went without you.
    let news_body: Vec<UiNode> = if state.news.is_empty() {
        vec![text_node("today.news.empty", "summary", "Nothing new.", Some("soft"))]
    } else {
        let rows: Vec<UiNode> = state.news.iter().map(|news| news_row(state, news, ctx.busy)).collect();
        with_dividers("today.news", rows)
    };
    body.push(section("today.news", "Went without you", None, vec![card("today.news.card", news_body)]));

    // Footnote: the truthful note that demo.note carries (fixture or live).
    if !state.demo.note.is_empty() {
        body.push(UiNode::Row(UiRow {
            id: "today.footnote".into(),
            row_kind: "info".into(),
            icon: Some(ICON_INFO.into()),
            avatar: None,
            title: state.demo.note.clone(),
            summary: None,
            meta: None,
            chips: Vec::new(),
            trailing: None,
            tone: Some("grey".into()),
            enabled: true,
            action: None,
            a11y: Some(a11y(&state.demo.note, None, None, None, None)),
        }));
    }

    tree.body = body;
    let tab = if state.tab.is_empty() { "today" } else { state.tab.as_str() };
    finish(tree, state, ctx, Some(tabbar_for(tab, state.waiting_count)))
}

/// The live-ready tool pills, in the shell order: Search, Journal, Graph, Members, Trust.
fn tools(busy: bool) -> Vec<UiTool> {
    let items = [
        ("search", "Search", "openSearch"),
        ("journal", "Journal", "openJournal"),
        ("graph", "Graph", "openGraph"),
        ("members", "Members", "openMembers"),
        ("trust", "Trust", "openTrust"),
    ];
    items
        .iter()
        .map(|(id, label, open)| UiTool {
            id: format!("today.tool.{id}"),
            label: (*label).into(),
            icon: (*id).into(),
            enabled: !busy,
            action: action(open),
        })
        .collect()
}

fn day_strip(state: &AppState) -> UiNode {
    let days = state
        .days
        .iter()
        .enumerate()
        .map(|(index, day)| UiDay {
            id: format!("today.day[{index}]"),
            index,
            weekday: day.weekday.clone(),
            day: day.day.clone(),
            label: day.label.clone(),
            selected: day.selected,
            action: action("selectDay").param("index", json!(index)),
            a11y: Some(UiA11y {
                label: Some(day.label.clone()),
                hint: Some("Shows this day".into()),
                value: Some(if day.selected { "Selected" } else { "Not selected" }.into()),
                role: Some("button".into()),
                selected: Some(day.selected),
                disabled: Some(false),
            }),
        })
        .collect();
    UiNode::DayStrip(UiDayStrip { id: "today.days".into(), label: "Days".into(), days })
}

/// Title-cases a raw status or kind ("waits" -> "Waits", "agent" -> "Agent").
fn capitalise(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Kind chip label mapping from the shells: price/agent/note/page/variety/report, else
/// capitalised.
fn kind_label(kind: &str) -> String {
    match kind.to_lowercase().as_str() {
        "price" => "Price".into(),
        "agent" => "Agent".into(),
        "note" => "Note".into(),
        "page" => "Page".into(),
        "variety" => "Variety".into(),
        "report" => "Report".into(),
        other => capitalise(other),
    }
}

fn kind_tone(kind: &str) -> &'static str {
    if kind.eq_ignore_ascii_case("agent") { "teal" } else { "grey" }
}

fn waiting_row(item: &Item, busy: bool) -> UiNode {
    let status = capitalise(&item.status);
    let enabled = !busy;
    let label = spoken(&[&item.title, &format!("{}, {}", item.by, item.when), &item.summary, &status]);
    let mut chips = vec![UiChip { id: String::new(), text: status, tone: Some("yellow".into()), icon: None }];
    if !item.kind.is_empty() {
        chips.push(UiChip { id: String::new(), text: kind_label(&item.kind), tone: Some(kind_tone(&item.kind).into()), icon: None });
    }
    UiNode::Row(UiRow {
        id: format!("row.item.{}", item.id),
        row_kind: "waiting".into(),
        icon: Some(item.icon.clone()),
        avatar: None,
        title: item.title.clone(),
        summary: if item.summary.is_empty() { None } else { Some(item.summary.clone()) },
        meta: Some(format!("by {} · {}", item.by, item.when)),
        chips,
        trailing: chevron(),
        tone: Some(icon_tone(&item.icon).into()),
        enabled,
        action: if enabled { Some(action("openItem").param("id", json!(item.id))) } else { None },
        a11y: Some(a11y(&label, Some("Opens review"), if enabled { Some("button") } else { None }, None, Some(!enabled))),
    })
}

/// The page a task/news row opens, when the state carries it.
fn page_for<'a>(state: &'a AppState, page_id: &Option<String>) -> Option<&'a crate::app::Page> {
    let id = page_id.as_deref()?;
    state.pages.iter().find(|page| page.id == id)
}

fn task_row(state: &AppState, task: &Task, busy: bool) -> UiNode {
    let target = page_for(state, &task.page_id);
    let open = target.is_some() && !busy;
    let mut parts: Vec<&str> = vec![&task.title, &task.detail, &task.when];
    let opens = target.map(|page| format!("Opens {}.", page.title));
    if let Some(opens) = opens.as_deref() {
        parts.push(opens);
    }
    let label = spoken(&parts);
    UiNode::Row(UiRow {
        id: format!("row.task.{}", task.id),
        row_kind: "task".into(),
        icon: Some(task.icon.clone()),
        avatar: None,
        title: task.title.clone(),
        summary: if task.detail.is_empty() { None } else { Some(task.detail.clone()) },
        meta: None,
        chips: vec![UiChip { id: String::new(), text: task.when.clone(), tone: Some("grey".into()), icon: None }],
        trailing: if open { chevron() } else { None },
        tone: Some(icon_tone(&task.icon).into()),
        enabled: !busy,
        action: if open { Some(action("openPage").param("id", json!(target.map(|page| page.id.clone()).unwrap_or_default()))) } else { None },
        a11y: Some(a11y(&label, if open { Some("Opens page") } else { None }, if open { Some("button") } else { None }, None, if open { Some(false) } else { None })),
    })
}

fn news_row(state: &AppState, news: &News, busy: bool) -> UiNode {
    let target = page_for(state, &news.page_id);
    let open = target.is_some() && !busy;
    let mut parts: Vec<&str> = vec![&news.title, &news.summary, &news.when];
    let opens = target.map(|page| format!("Opens {}.", page.title));
    if let Some(opens) = opens.as_deref() {
        parts.push(opens);
    }
    let label = spoken(&parts);
    UiNode::Row(UiRow {
        id: format!("row.news.{}", news.id),
        row_kind: "news".into(),
        icon: Some(news.icon.clone()),
        avatar: None,
        title: news.title.clone(),
        summary: if news.summary.is_empty() { None } else { Some(news.summary.clone()) },
        meta: Some(news.when.clone()),
        chips: Vec::new(),
        trailing: if open { chevron() } else { None },
        tone: Some(icon_tone(&news.icon).into()),
        enabled: !busy,
        action: if open { Some(action("openPage").param("id", json!(target.map(|page| page.id.clone()).unwrap_or_default()))) } else { None },
        a11y: Some(a11y(&label, if open { Some("Opens page") } else { None }, if open { Some("button") } else { None }, None, if open { Some(false) } else { None })),
    })
}

fn all_tasks_row(busy: bool) -> UiNode {
    let enabled = !busy;
    UiNode::Row(UiRow {
        id: "today.tasks.all".into(),
        row_kind: "info".into(),
        icon: None,
        avatar: None,
        title: "All tasks".into(),
        summary: None,
        meta: None,
        chips: Vec::new(),
        trailing: chevron(),
        tone: None,
        enabled,
        action: if enabled { Some(action("openTasks")) } else { None },
        a11y: Some(a11y("All tasks", Some("Opens all tasks"), if enabled { Some("button") } else { None }, None, Some(!enabled))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppCore;

    const FIXTURE: &str = include_str!("../../../mvp/fixture.json");

    fn fixture_state() -> AppState {
        AppCore::new(FIXTURE).expect("fixture").state().clone()
    }

    fn ids(tree: &UiTree) -> Vec<String> {
        serde_json::to_value(tree).unwrap()["body"]
            .as_array()
            .unwrap()
            .iter()
            .map(|node| node["id"].as_str().unwrap_or("").to_string())
            .collect()
    }

    #[test]
    fn fixture_today_has_no_tools_and_the_shared_sections() {
        let state = fixture_state();
        let tree = present_today(&state, &PresentContext::fixture());
        assert_eq!(tree.screen, "today");
        assert_eq!(tree.topbar.title, "Today");
        assert!(tree.tools.is_empty());
        assert!(tree.banner.is_none());
        assert_eq!(ids(&tree)[0], "today.greeting");
        let value = serde_json::to_value(&tree).unwrap();
        let titles: Vec<&str> = value["body"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node["kind"] == "section")
            .map(|node| node["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, vec!["Waiting for you", "Your day", "Went without you"]);
        assert_eq!(value["body"][0]["text"], "Good morning, Me");
        assert_eq!(value["body"][1]["text"], "Thursday 31 December");
        assert_eq!(value["tabbar"]["selected"], "today");
        assert_eq!(value["tabbar"]["badge"], 5);
    }

    #[test]
    fn live_ready_today_adds_the_five_tool_pills() {
        let mut state = fixture_state();
        state.screen = "today".into();
        let ctx = PresentContext::live(super::super::PresentConnection::ready(
            "http://127.0.0.1:4850", "larkmoor", "Ana", "manage", "just now",
        ));
        let tree = present_today(&state, &ctx);
        let labels: Vec<&str> = tree.tools.iter().map(|tool| tool.label.as_str()).collect();
        assert_eq!(labels, vec!["Search", "Journal", "Graph", "Members", "Trust"]);
        assert!(tree.tools.iter().all(|tool| tool.enabled));
        assert!(tree.banner.is_none());
        // The All tasks row appears inside Your day only when live-ready.
        let value = serde_json::to_value(&tree).unwrap();
        assert!(value["body"].to_string().contains("\"today.tasks.all\""));
    }

    #[test]
    fn error_and_busy_states_disable_tools_and_rows() {
        let mut state = fixture_state();
        let mut ctx = PresentContext::live(super::super::PresentConnection {
            status: "offline".into(),
            retryable: true,
            ..Default::default()
        });
        ctx.busy = true;
        let tree = present_today(&state, &ctx);
        assert!(tree.tools.is_empty(), "not ready: no tools");
        let banner = tree.banner.as_ref().expect("banner");
        assert_eq!(banner.kind, "warn");
        assert!(banner.action.is_none(), "busy suppresses the retry action");
        let value = serde_json::to_value(&tree).unwrap();
        assert!(value["body"].to_string().contains("\"enabled\":false"));
        state.toast = Some(crate::app::Toast { kind: "ok".into(), text: "Saved".into() });
        let tree = present_today(&state, &ctx);
        assert_eq!(tree.a11y.as_ref().unwrap().announce.as_deref(), Some("Saved"));
        assert_eq!(tree.overlay.as_ref().unwrap().toast.as_ref().unwrap().text, "Saved");
    }
}
