//! `factkeep server`, started as a program and spoken to over plain sockets, so that nothing hides what is sent.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod app;
mod attacks;
mod client;
mod commands;
mod computers;
mod files;
mod joining;
mod keys;
mod logins;
mod pages;
mod people;
mod playbooks;
mod running;
mod scopes;
mod team;
mod tools;
mod walk;
