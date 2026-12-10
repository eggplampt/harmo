//! Writes RESULTS.md: how the engine's labels compare with the experts', with its known weaknesses.

pub mod figures;
pub mod judged;
pub mod markdown;
mod markdown_text;
pub mod record;
pub mod set_names;
#[cfg(test)]
mod tests;
