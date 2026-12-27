//! `factkeep server`, started as a program and spoken to over plain sockets, so that nothing hides what is sent.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod actions;
mod agent_tools;
mod app;
mod attacks;
mod bundles;
mod client;
mod collections;
mod commands;
mod computers;
mod databases;
mod day;
mod described;
mod edges;
mod editing;
mod files;
mod folders;
mod holds;
mod hooks;
mod joining;
mod keys;
#[cfg(unix)]
mod left_over;
mod links;
mod lists;
mod logins;
mod members;

mod names;
mod page_actions;
mod pages;
mod people;
mod people_actions;
mod people_first;
mod place;
mod placing;
mod playbooks;
mod plugins;
mod properties;
mod protocol;
mod questions;
mod reads;
mod results;
mod running;
mod scopes;
mod shapes;
mod small_edits;
mod spaces;
mod starting;
mod team;
mod tips;
mod tools;
mod trash;
mod walk;
