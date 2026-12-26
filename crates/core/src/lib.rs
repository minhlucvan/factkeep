//! Pure rules over facts. Callers read and write; this crate only decides.

mod artifact;
mod bundles;
mod collections;
mod editing;
mod fields;
mod past;
mod plain;
mod playbooks;
mod review;
mod runs;
mod scopes;
mod spread;
mod staleness;
mod surface;
mod tasks;
#[cfg(test)]
mod testing;
mod tips;
mod triggers;

pub use artifact::{
    Approval, Block, Chart, Found, Grid, Mark, Problem, Shape, Spot, Stand, Standing, Style, approval,
    blocks, find, left_out, number, problems, standing, verdicts, weight,
};
pub use bundles::{LONGEST_RUN, MOST_FOUND, answer_problem, bundle_problem};
pub use collections::{Column, Group, PageRow, arranged, columns};
pub use editing::{
    Clash, Item, Kind, Left, Line, Look, Part, Row, Says, Side, Unsaved, Word, joined, parts, saved,
};
pub use fields::{Field, Held, Unwritten, fields, with_field};
pub use past::{public_by, versions_public_by};
pub use plain::{cell, markdown, visible, visible_json};
pub use playbooks::playbook_problem;
pub use review::{Finding, Reason, review};
pub use runs::{
    RunStage, StepRecord, StepStage, barred, counts_as, has_begun, is_stuck, needs_a_yes, passed_on,
    run_stage, stands_by, step_stage,
};
pub use scopes::{HOW_WE_WORK, applied, outside, pages};
pub use staleness::stale;
pub use surface::{Rendered, Surface, render};
pub use tasks::{
    Brake, LONGEST_CLAIM, MOST_ASKED, MOST_DEPTH, MOST_TRIES, Turn, brake, circle, holds, inputs, turn,
};
pub use tips::{
    FADES_AFTER, Fitting, MOST_TIPS, Outcome, Verdicts, fades, outcome, tip_places, version_for, words,
};
pub use triggers::{MOST_FAILURES, MOST_PER_DAY, Stop, day_of, is_of_a_bundle, newest_day, stop};
