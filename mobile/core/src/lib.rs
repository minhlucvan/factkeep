//! Lab facade for the mobile port: the Today view model's logic lives here.
//!
//! The shape of this slice is the architecture: the native shell receives a
//! typed view model from Rust and only draws it. The lab uses a C ABI so the
//! host SwiftUI render can link without a toolchain that is absent here; a
//! production crate exposes the same facade through UniFFI.

// `app` is the production-shaped headless core shared by the native shells.
// It is public so the UniFFI facade crate (mobile/uniffi) can wrap it without
// reaching into the lab C ABI below; the C ABI is lab-only and will retire.
pub mod app;
pub mod headless;
pub mod presenters;
pub mod ports;
pub mod effects;
pub mod store;

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::{Deserialize, Serialize};

/// The screen contract, as authored in `mobile/spec/today.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayFixture {
    pub model: TodayInput,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayInput {
    pub topbar: Topbar,
    pub greeting: String,
    pub date: String,
    pub days: Vec<DayInput>,
    pub sections: Vec<SectionInput>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topbar {
    pub title: String,
    pub menu_label: String,
    pub back_label: String,
    pub forward_label: String,
    pub nav_label: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayInput {
    pub weekday: String,
    pub day: String,
    pub label: String,
    #[serde(default)]
    pub selected: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionInput {
    pub id: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub action: Option<ActionInput>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionInput {
    pub kind: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub intent: String,
}

/// What the native shell draws. All player-visible text has been made safe by
/// the core, and every derived value (selected day, counts, empty states) is
/// computed here rather than in Swift/Kotlin.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayView {
    pub topbar: TopbarView,
    pub greeting: String,
    pub date: String,
    pub days: Vec<DayView>,
    pub selected_day_index: usize,
    pub sections: Vec<SectionView>,
    pub counts: Counts,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopbarView {
    pub title: String,
    pub menu_label: String,
    pub back_label: String,
    pub forward_label: String,
    pub nav_label: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub weekday: String,
    pub day: String,
    pub label: String,
    pub selected: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionView {
    pub id: String,
    pub title: String,
    pub body: String,
    pub action: Option<ActionView>,
    pub empty: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionView {
    pub kind: String,
    pub label: String,
    pub icon: Option<String>,
    pub intent: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub days: usize,
    pub sections: usize,
    pub actions: usize,
}

/// Build the Today view model from the authored fixture.
///
/// Text that a terminal would act on is escaped by `factkeep_core::visible`;
/// this is the lab's use of the shared pure core. The production facade will
/// add the store/client operations over `factkeep-app` and `store-remote`.
pub fn today_view(input_json: &str) -> Result<TodayView, String> {
    let fixture: TodayFixture = serde_json::from_str(input_json).map_err(|error| format!("today input is not valid: {error}"))?;
    let input = fixture.model;
    if input.days.is_empty() {
        return Err("today needs at least one day".into());
    }
    if input.days.iter().filter(|day| day.selected).count() > 1 {
        return Err("today has more than one selected day".into());
    }
    let selected_day_index = input.days.iter().position(|day| day.selected).unwrap_or(0);
    let days: Vec<DayView> = input
        .days
        .iter()
        .enumerate()
        .map(|(index, day)| DayView {
            weekday: visible(&day.weekday),
            day: visible(&day.day),
            label: visible(&day.label),
            selected: index == selected_day_index,
        })
        .collect();
    let mut actions = 0;
    let sections: Vec<SectionView> = input
        .sections
        .iter()
        .map(|section| {
            let action = section.action.as_ref().map(|action| {
                actions += 1;
                ActionView {
                    kind: visible(&action.kind),
                    label: visible(&action.label),
                    icon: action.icon.as_deref().map(visible),
                    intent: visible(&action.intent),
                }
            });
            let title = visible(&section.title);
            let body = visible(&section.body);
            SectionView {
                id: visible(&section.id),
                empty: title.starts_with("Nothing") || body.starts_with("Nothing"),
                title,
                body,
                action,
            }
        })
        .collect();
    Ok(TodayView {
        topbar: TopbarView {
            title: visible(&input.topbar.title),
            menu_label: visible(&input.topbar.menu_label),
            back_label: visible(&input.topbar.back_label),
            forward_label: visible(&input.topbar.forward_label),
            nav_label: visible(&input.topbar.nav_label),
        },
        greeting: visible(&input.greeting),
        date: visible(&input.date),
        days,
        selected_day_index,
        sections,
        counts: Counts { days: input.days.len(), sections: input.sections.len(), actions },
    })
}

fn visible(text: &str) -> String {
    factkeep_core::visible(text)
}

/// C ABI for the host render. Returns NULL on invalid input.
///
/// The lab deliberately uses a narrow C surface so Swift can link on a machine
/// without Xcode; production uses UniFFI-generated Swift/Kotlin bindings.
///
/// # Safety
/// `input_json` must be a valid NUL-terminated UTF-8 string or NULL.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fk_today_view(input_json: *const c_char) -> *mut c_char {
    let done = catch_unwind(AssertUnwindSafe(|| -> Option<*mut c_char> {
        if input_json.is_null() {
            return None;
        }
        let input = unsafe { CStr::from_ptr(input_json) }.to_str().ok()?;
        let view = today_view(input).ok()?;
        let json = serde_json::to_string(&view).ok()?;
        CString::new(json).ok().map(CString::into_raw)
    }));
    done.ok().flatten().unwrap_or(std::ptr::null_mut())
}

/// Frees a string returned by [`fk_today_view`].
///
/// # Safety
/// `value` must be a pointer returned by `fk_today_view` and not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fk_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../spec/today.json");

    fn fixture() -> serde_json::Value {
        serde_json::from_str(FIXTURE).expect("fixture is JSON")
    }

    #[test]
    fn today_derives_the_selected_day_and_counts() {
        let view = today_view(FIXTURE).expect("fixture is valid");
        assert_eq!(view.selected_day_index, 1);
        assert_eq!(view.counts.days, 8);
        assert_eq!(view.counts.sections, 3);
        assert_eq!(view.counts.actions, 2);
        assert!(view.days[1].selected);
        assert_eq!(view.days[1].label, "Thursday 31 December");
        assert!(view.sections.iter().all(|section| section.empty));
        assert!(view.sections[0].action.is_none());
        assert_eq!(view.sections[1].action.as_ref().map(|action| action.label.as_str()), Some("New task"));
        assert_eq!(view.sections[2].action.as_ref().map(|action| action.kind.as_str()), Some("link"));
    }

    #[test]
    fn today_escapes_text_that_a_terminal_would_act_on() {
        let mut input = fixture();
        input["model"]["greeting"] = serde_json::json!("Good morning, Me\u{1b}[31m");
        let raw = serde_json::to_string(&input).expect("JSON");
        let view = today_view(&raw).expect("valid fixture");
        assert!(view.greeting.contains("\\u{1b}"), "{greeting}", greeting = view.greeting);
    }

    #[test]
    fn today_refuses_two_selected_days_and_invalid_json() {
        let mut input = fixture();
        input["model"]["days"][0]["selected"] = serde_json::json!(true);
        let raw = serde_json::to_string(&input).expect("JSON");
        assert!(today_view(&raw).unwrap_err().contains("more than one selected day"));
        assert!(today_view("not json").unwrap_err().contains("not valid"));
    }

    #[test]
    fn the_c_abi_returns_allocated_json_and_frees_it() {
        let input = CString::new(FIXTURE).expect("no NUL");
        let raw = unsafe { fk_today_view(input.as_ptr()) };
        assert!(!raw.is_null());
        let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("UTF-8").to_owned();
        assert!(text.contains("\"selectedDayIndex\":1"), "{text}");
        unsafe { fk_string_free(raw) };
        assert!(unsafe { fk_today_view(std::ptr::null()) }.is_null());
    }
}
