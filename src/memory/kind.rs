//! The kinds of memory, each documented with its sources like a rule,
//! and the values of their parameters.

use crate::engine::rule::{Citation, Param};

/// A kind of memory: what the listener keeps of one kind of thing heard, and how long it lasts.
/// A kind's parameters, such as a rate of fading, can be overridden at runtime
/// as `<kind id>.<name>` beside the rule weights.
#[derive(Clone, Copy)]
pub struct MemoryKind {
    pub id: &'static str,
    pub summary: &'static str,
    pub citations: &'static [Citation],
    pub params: &'static [Param],
}

/// Every kind of memory.
pub const KINDS: &[MemoryKind] = &[
    super::pitch::PITCH,
    super::key_memory::KEY_HELD,
    super::key_memory::OPEN_ITEMS,
    super::key_memory::CADENCES_HEARD,
    super::explained::EXPLAINED_NOTES,
];

/// The values of each kind's parameters, in the order of `KINDS`.
#[derive(Clone, Debug, PartialEq)]
pub struct MemoryParams(Vec<Vec<f64>>);

impl Default for MemoryParams {
    fn default() -> MemoryParams {
        MemoryParams(KINDS.iter().map(|kind| kind.params.iter().map(|p| p.default).collect()).collect())
    }
}

impl MemoryParams {
    /// Returns the values of a kind's parameters.
    pub fn of(&self, kind: &MemoryKind) -> &[f64] {
        let index = KINDS.iter().position(|k| k.id == kind.id).expect("the kind is listed in KINDS");
        &self.0[index]
    }

    /// Sets the parameter that a key `<kind id>.<parameter name>` names,
    /// and reports whether it names one.
    pub fn set(&mut self, key: &str, value: f64) -> bool {
        let Some((id, name)) = key.rsplit_once('.') else { return false };
        let Some(index) = KINDS.iter().position(|k| k.id == id) else { return false };
        let Some(param) = KINDS[index].params.iter().position(|p| p.name == name) else { return false };
        self.0[index][param] = value;
        true
    }

    /// Returns every parameter value that differs from its default, keyed by `<kind id>.<name>`.
    pub fn overridden(&self) -> Vec<(String, f64)> {
        let kinds = KINDS.iter().zip(&self.0);
        let changed = |(kind, values): (&MemoryKind, &Vec<f64>)| {
            let pairs = kind.params.iter().zip(values.iter());
            let changed = pairs.filter(|(p, v)| p.default != **v);
            changed.map(|(p, v)| (format!("{}.{}", kind.id, p.name), *v)).collect::<Vec<_>>()
        };
        kinds.flat_map(changed).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_parameter_can_be_overridden_by_its_key() {
        let mut params = MemoryParams::default();
        params.set("memory.pitch.half_life", 8.0);
        assert_eq!(params.of(&super::super::pitch::PITCH)[0], 8.0);
    }

    #[test]
    fn a_key_that_names_no_parameter_is_refused() {
        assert!(!MemoryParams::default().set("memory.pitch.nothing", 8.0));
    }
}
