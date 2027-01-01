//! Pure rules over facts. Callers read and write; this crate only decides.

mod artifact;
mod bundles;
mod canvas;
mod collections;
mod editing;
mod face;
mod fields;
mod fitting;
mod fixed;
mod folder;
mod formula;
mod found;
mod gates;
mod held_checks;
mod hints;
mod holds;
mod kind_rules;
mod kind_sets;
mod kind_words;
mod mandates;
mod messages;
mod nearest;
mod numbers;
mod order;
mod outlet;
mod page_kinds;
mod passages;
mod past;
mod plain;
mod playbooks;
mod power;
mod readings;
mod renewed;
mod review;
mod runs;
mod scopes;
mod shape;
mod sources;
mod space_files;
mod spread;
mod staleness;
mod steps;
mod surface;
mod tasks;
#[cfg(test)]
mod testing;
mod text_parts;
mod ticks;
mod ties;
mod tips;
mod triggers;
mod trust;
mod trying;
mod types;
mod value_story;
mod views;
mod walls;
mod word_edits;

pub use artifact::{
    Approval, Block, Chart, Found, Grid, Mark, PageChange, Problem, Shape, Spot, Stand, Standing, Style,
    about, approval, artifacts, blocks, by_a_person, find, has_fields_above, is_all_their_own, left_out,
    left_out_but, number, page_changes, problems, standing, that_stand, verdicts, weight,
};
pub use bundles::{LONGEST_RUN, MOST_FOUND, answer_problem, bundle_problem};
pub use canvas::{
    CanvasOutline, OutlineElement, ProposalProblem, apply_proposal, canvas_outline, canvas_sources,
};
pub use collections::{
    Answer, Column, Gone, Group, PageRow, Seen, answered, arranged, columns, gone, repeats, seen, without,
};
pub use editing::{
    Boxed, Clash, Fold, Item, Kind, Leads, Left, Line, Link, Look, Names, PagePart, Part, Row, Says, Shows,
    Side, Unsaved, Word, as_tab, below, boxed, is_only_a_path, joined, led_on, link_as_written, links, parts,
    path_beside, saved, tab_of, tone,
};
pub use face::{face, face_columns, face_words, with_face};
pub use fields::{
    Field, FieldChange, FieldValue, Said, Unwritten, beside_fields, field_changes, fields, fits,
    is_same_value, said_of, with_field, with_fields_of,
};
pub use fitting::{Apart as ApartFrom, Unfitting, is_missing, unfit, unfit_changes, unfit_checks};
pub use fixed::{About as RuleAbout, FixedRule, OnlyPeople, Person as NeedsPerson, fixed_rules};
pub use folder::{
    Counting, Held, KeyLines, Left as LeftIn, Step, added_key, folder_problem, gives_orders, goes_back,
    held_content, held_name, imports, is_key_file, is_page_of, joined_lines, looks_like_a_key, loose,
    moved_path, no_key_in_a_recipe, other_lines, page_key, page_path, part_of, rule_that_counts, stands_with,
    step, takes_its_file_along, too_many, too_many_gone, twins,
};
pub use formula::{
    Added, Exact, Formula, Got, KindOf, KindPage, KnownPage, KnownPages, Lack, LeadsTo, LeftOut, Moment,
    Settled, Worked, added, added_in_words, as_if_written, formula_circle, formula_in_words, same_unit,
    settled, settled_anew, share, work_out, worked_values, written,
};
pub use found::{Fitting as Candidate, Hit, Sorted, Trust, joined_by_place, sorted};
pub use gates::{Unmet, description_for, rule_problem, rules_that_count, unmet};
pub use held_checks::{ApprovedCheck, HeldCheck, approved_check};
pub use hints::{Around, Hint, Hints, Led, MOST_HINTS, Why, hint_of_word, hints};
pub use holds::{Days, Holds, Stands, days, first_sentence, for_whom, holds_now, is_rule_for};
pub use kind_rules::{kind_rule_day, kind_rule_happens, kind_rule_in_words, kind_rule_problem};
pub use kind_sets::{ReadyKind, ReadySet, ready_sets};
pub use kind_words::{SaidKind, kind_in_words};
pub use mandates::words::{check_told, covers_in_words, in_one_line, told};
pub use mandates::{
    Against, Alone, Offered, Past, Together, Unfit, accepted_by, accepts_at, checked, compares_with, covers,
    in_words, is_corrected, kept_by_a_person, mandate_files_problem, mandate_problem, mandate_that_counts,
    needs_a_person_always, reaches_outside, ruling_on, stops, together, waits_for_a_yes, works_at,
};
pub use messages::halted;
pub use nearest::{near, nearest};
pub use numbers::Judged;
pub use order::{in_order, put_after};
pub use outlet::{Aside, Used, host_problem, may_reach, most_tokens};
pub use page_kinds::{
    Fixed, Standard, beyond_an_agent, checks_that_count, counting, is_standard, kind_by_place, standard,
    standard_page_problem, with_standard, word_for,
};
pub use passages::{Passage, passages};
pub use past::{public_by, versions_public_among, versions_public_by};
pub use plain::{cell, markdown, plain, visible, visible_json};
pub use playbooks::playbook_problem;
pub use power::{
    Power, above_power, came_to_power, has_power, is_asked_for, needs_yes, power_of, yes_counts,
};
pub use readings::{Aspect, Compared, Differs, MOST_NEW, New, Reading, since_a_yes};
pub use renewed::{NewValue, Renewed, renewed};
pub use review::{Finding, Reason, review};
pub use runs::{
    RunStage, StepRecord, StepStage, barred, counts_as, has_begun, is_stuck, needs_a_yes, passed_on,
    run_stage, stands_by, step_stage,
};
pub use scopes::{HOW_WE_WORK, applied, outside, pages};
pub use shape::{Misfit, misfits, shape_problem};
pub use sources::{Newest, Sources};
pub use space_files::{
    CLOSED, Difference, Differs as KindDiffers, FileProblem, KindFiles, NamedKind, changes_closed,
    checked_kinds, filled as filled_kind, is_closed_mark, kept_of_kind, kind_differences, kinds_as_seen,
    read_kinds, with_closed, write_kind,
};
pub use staleness::{stale, stale_through};
pub use steps::{
    LinkedPage, OldStep, PlanDoubt, PlanRead, PlannedQuestion, PlannedStep, Signs, Someone, StepsRead,
    Unsure, WorkStage, counted_at, is_left_out, nobody_signs, opened_again, read_plan, read_steps,
    same_plan_words, same_steps, same_words, signed_at, step_is_over, work_stage,
};
pub use surface::{Rendered, Surface, render};
pub use tasks::{
    Brake, LONGEST_CLAIM, MOST_ASKED, MOST_DEPTH, MOST_TRIES, Turn, brake, circle, gave_up, holds, inputs,
    turn,
};
pub use text_parts::{Lines as TextLines, NoSuchPart, Section, lines_of, sections, text_part};
pub use ticks::{Tick, as_words, put_below, ticks, with_ticks};
pub use ties::{
    Disagreement, Followed, Other, Shown, Tie, TieThere, Untaken, differing, disagreements, taken, ties,
    ties_there, with_tied_field,
};
pub use tips::{
    FADES_AFTER, Fitting, MOST_TIPS, Outcome, Verdicts, fades, outcome, tip_places, version_for, words,
};
pub use triggers::{MOST_FAILURES, MOST_PER_DAY, Stop, day_of, is_of_a_bundle, newest_day, stop};
pub use trust::{
    Decision as TrustDecision, Run as TrustRun, Standing as TrustStanding, may_give, may_run,
    standing as trust_standing,
};
pub use trying::{NotNow, asks, asks_the_same, can, judged};
pub use types::{
    Apart, Changes, Gives, Ground, Means, SaidBy, Type, TypeOf, apart, changes, gates_of, meant_then,
    properties_of_folder, properties_of_page, type_of,
};
pub use value_story::{Began, stand_without, value_alone, value_since, value_story};
pub use views::{
    Respelled, RowsRead, ViewAdded, ViewCell, ViewColumns, ViewFault, ViewFollow, ViewGives, ViewGroup,
    ViewHistory, ViewLack, ViewLand, ViewOtherUnit, ViewPiece, ViewReader, ViewReads, ViewResult, ViewRow,
    ViewRows, ViewSource, ViewStep, ViewThen, ViewThing, ViewTold, ViewValue, ViewWent, ViewWorld,
    nesting_problem, part_problem, setting_problem, too_many_followed, too_many_versions, view_columns,
    view_faults, view_follows, view_names, view_reads, view_results, view_rows, view_said, view_went,
    with_view_names, with_view_words,
};
pub use walls::{Moved, Readers, Rights, Sight, Wall, Walls};
pub use word_edits::{WordEdits, nearly, once};
