//! The model router: the two doors that agents and window programs speak, and the provider calls behind them.
//!
//! The router owns no keys of its own and no space. A profile token names the workspace, profile and route, and the
//! server's `route_plan` resolves it against the current settings and vault for each call. A door is a compatible
//! pass-through: it rewrites the `model` field to the model of the attempt it tries and adds the provider's key.

mod doors;
mod upstream;
mod usage;

pub(crate) use doors::{anthropic_messages, openai_chat, openai_models};

#[cfg(test)]
mod tests;
