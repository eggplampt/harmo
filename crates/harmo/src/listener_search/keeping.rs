//! What the search by evidence, and the search that holds a listener state, keep after each slice in place of
//! pruning by score (`Config::hold_by_evidence`), with what they carry from one slice to the next.

use super::answers::Carried;
use super::evidence::{SafetyStop, hold_by_evidence};
use super::passengers::Passenger;
use super::{chord, cloud, hold, holding, passengers, watch};
use crate::engine::layers::Layers;
use crate::engine::merged::Merged;
use crate::engine::model::KeyHypothesisId;
use crate::engine::moment::Moment;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Config;
use crate::engine::search::pending::{Pending, PendingKeyHypothesis};
use crate::listener_search::audit::{self, SliceAudit};
use crate::memory::key::play::KeysNow;
use crate::theory::key::Key;
use std::collections::HashMap;

/// The hypotheses kept of one slice, with what the record of pasts and the key memory take from them.
pub struct Kept {
    pub hypotheses: Vec<PendingKeyHypothesis>,
    /// For each hypothesis kept, the pasts merged into it and the answers carried beside those it opens after.
    pub pasts: Vec<Vec<Merged>>,
    /// For each hypothesis kept, the keys in play in its state.
    pub keys_now: Vec<KeysNow>,
}

/// What the search by evidence carries from one slice to the next.
pub struct Keeping<'a> {
    config: &'a Config,
    rules: &'a RuleSet,
    settled_keys: Vec<Key>,
    cloud_marks: Vec<u8>,
    cloud_carriers: Vec<usize>,
    passengers: Vec<Passenger>,
    /// How many of the hypotheses stored after the last slice are states held. Those after them are answers carried
    /// beside the states (`answers`), extended and opened after as those held are.
    pub states_held: usize,
    beside: Vec<(usize, f32)>,
    carried_answers: Carried,
    /// Where the safety stop cut what the search held.
    pub safety_stops: Vec<SafetyStop>,
}

impl<'a> Keeping<'a> {
    pub fn new(config: &'a Config, rules: &'a RuleSet) -> Keeping<'a> {
        Keeping {
            config,
            rules,
            settled_keys: Vec::new(),
            cloud_marks: Vec::new(),
            cloud_carriers: Vec::new(),
            passengers: Vec::new(),
            states_held: 0,
            beside: Vec::new(),
            carried_answers: Carried::default(),
            safety_stops: Vec::new(),
        }
    }

    /// Keeps the hypotheses of the slice that the notes have not ruled out, recording what became of them in
    /// `audits` where the search records it.
    pub fn keep(
        &mut self,
        pending: &mut Pending,
        moment: &Moment,
        audit: &mut Option<SliceAudit>,
        audits: &mut Vec<SliceAudit>,
    ) -> Kept {
        let (config, rules, index) = (self.config, self.rules, moment.index);
        let (mut pasts, mut keys_now, mut answers_before) = (Vec::new(), Vec::new(), Vec::new());
        let clouds = config.cloud_keys || config.cloud_chords || config.cloud_changes;
        let unstopped = Config { safety_stop: 0, ..config.clone() };
        let heard = config.listener_state.then(|| chord::hear_all(pending, moment));
        let (mut kept, _, ruled) = hold_by_evidence(pending, moment, (&unstopped, rules), heard.as_ref());
        let mut listener_stop = None;
        if watch::is_on() {
            let fate = |h: &PendingKeyHypothesis| {
                let reason = heard.as_ref().and_then(|heard| heard.ruled[h.reads.0 as usize]);
                reason.map_or("no chord entry".to_string(), |r| format!("ruled: {}", r.name()))
            };
            watch::dropped(pending, moment, &pending.key.hypotheses, &kept, &fate);
        }
        if config.listener_state {
            let record = audit.as_mut().map(|audit| audit.listener.insert(Default::default()));
            let mut holding =
                hold(pending, moment, (kept, &mut self.settled_keys, &self.carried_answers), record);
            if config.safety_stop > 0 && holding.states > config.safety_stop {
                listener_stop = Some(SafetyStop { slice: index, held: holding.states });
                let before = watch::is_on().then(|| holding.kept.clone());
                holding.cut(config.safety_stop);
                if let Some(before) = before {
                    let stopped = |_: &_| "safety stop".to_string();
                    watch::dropped(pending, moment, &before, &holding.kept, &stopped);
                }
            }
            (kept, pasts, keys_now) = (holding.kept, holding.pasts, holding.keys);
            answers_before = holding.answers_before;
            (self.states_held, self.beside) = (holding.states, holding.beside);
        }
        let tested = kept.len();
        if clouds {
            (self.cloud_marks, self.cloud_carriers) = cloud::marks(pending, moment, &kept, config);
            if !config.cloud_members_held && !config.cloud_carry {
                (kept, self.cloud_marks) =
                    cloud::without_dormant(kept, std::mem::take(&mut self.cloud_marks));
                keys_now.clear();
            }
        }
        let held = kept.len();
        let stop = (config.safety_stop > 0 && held > config.safety_stop && !config.listener_state)
            .then_some(SafetyStop { slice: index, held });
        if stop.is_some() {
            if watch::is_on() {
                let (within, _) = kept.split_at(config.safety_stop);
                watch::dropped(pending, moment, &kept, within, &|_| "safety stop".into());
            }
            kept.truncate(config.safety_stop);
            pasts.truncate(config.safety_stop);
            keys_now.truncate(config.safety_stop);
            self.cloud_marks.truncate(config.safety_stop);
            self.cloud_carriers.truncate(config.safety_stop);
        }
        self.safety_stops.extend(stop.or(listener_stop));
        if let Some(mut audit) = audit.take() {
            let counts = [(tested, held), (held, kept.len())];
            audit::record_held(&mut audit, pending, ruled, counts);
            audits.push(audit);
        }
        if std::env::var_os("HARMO_CLOUD_COUNT").is_some() {
            cloud::count(pending, &kept, &self.cloud_marks, Some(held));
        }
        if std::env::var_os("HARMO_CLOUD_TRACE").is_some() {
            cloud::trace(pending, moment, &kept, rules);
        }
        for (pasts, answers) in pasts.iter_mut().zip(answers_before) {
            pasts.extend(answers);
        }
        Kept { hypotheses: kept, pasts, keys_now }
    }

    /// Brings what is carried up to the hypotheses stored after the slice: the answers carried beside the states
    /// held, the keys in play, and, in the trial of unsettled readings, the hypotheses set aside and brought back.
    /// `extended` gives, for each hypothesis stored, the hypothesis it extends, if it opened no new segment.
    pub fn after_storing(
        &mut self,
        beam: &mut Vec<KeyHypothesisId>,
        (extended, keys_now): (&[Option<KeyHypothesisId>], Vec<KeysNow>),
        layers: &mut Layers,
        moment: (&[crate::score::slicing::Slice], usize),
    ) {
        if !self.config.listener_state {
            self.states_held = beam.len();
        }
        self.carried_answers = holding::carried(beam, self.states_held, &self.beside);
        if let Some(&first) = beam.first().filter(|_| !keys_now.is_empty()) {
            layers.key_memory.record_keys_now(first, keys_now);
        }
        let carry = self.config.cloud_carry && !self.cloud_marks.is_empty();
        let dormant: Vec<bool> = (self.cloud_marks.iter().zip(&self.cloud_carriers))
            .map(|(m, &c)| m & cloud::DORMANT != 0 && c < self.cloud_marks.len())
            .collect();
        if !self.cloud_marks.is_empty() {
            layers.cloud.resize(beam.first().map_or(layers.cloud.len(), |b| b.0 as usize), 0);
            layers.cloud.append(&mut self.cloud_marks);
        }
        if carry {
            self.carry_passengers(beam, extended, &dormant, (layers, moment));
        }
    }

    /// Carries the hypotheses set aside in the trial of unsettled readings with their carriers, and brings back those
    /// that the notes or the loss of their carrier release.
    fn carry_passengers(
        &mut self,
        beam: &mut Vec<KeyHypothesisId>,
        extended: &[Option<KeyHypothesisId>],
        dormant: &[bool],
        (layers, (slices, index)): (&mut Layers, (&[crate::score::slicing::Slice], usize)),
    ) {
        let mut extensions: HashMap<KeyHypothesisId, KeyHypothesisId> = HashMap::new();
        for (stored, parent) in beam.iter().zip(extended) {
            if let Some(parent) = parent {
                extensions.entry(*parent).or_insert(*stored);
            }
        }
        let (mut carried, released) = passengers::carry(
            std::mem::take(&mut self.passengers),
            &extensions,
            (layers, slices, index),
            self.rules,
        );
        layers.cloud.resize(layers.key.len(), 0);
        let joining: Vec<Passenger> = (0..beam.len())
            .filter(|&i| dormant[i])
            .map(|i| Passenger { hypothesis: beam[i], carrier: beam[self.cloud_carriers[i]] })
            .collect();
        let carrier_of: HashMap<KeyHypothesisId, KeyHypothesisId> =
            joining.iter().map(|p| (p.hypothesis, p.carrier)).collect();
        for passenger in &mut carried {
            if let Some(&carrier) = carrier_of.get(&passenger.carrier) {
                passenger.carrier = carrier;
            }
        }
        carried.extend(joining);
        self.passengers = carried;
        *beam = beam.iter().zip(dormant).filter(|(_, d)| !**d).map(|(b, _)| *b).chain(released).collect();
        (self.states_held, self.carried_answers) = (beam.len(), Default::default());
        if std::env::var_os("HARMO_CLOUD_COUNT").is_some() {
            eprintln!("cloudcarry carried {} held {}", self.passengers.len(), beam.len());
        }
    }

    /// Reports the size of the record of pasts, with `HARMO_LISTENER_TRACE` set.
    pub fn finish(&self, layers: &Layers, slices: usize) {
        if self.config.listener_state && std::env::var_os("HARMO_LISTENER_TRACE").is_some() {
            let (entries, hearings, bytes) = layers.merged.size();
            eprintln!(
                "listener record slices={slices} hypotheses={} entries={entries} pasts={hearings} bytes={bytes}",
                layers.key.len()
            );
        }
    }
}

/// Sets the trial switches that the rules and the key memory read (`alternative`), and, in the search that holds
/// a listener state, the key set (`merge`), before a piece is searched.
pub fn prepare(config: &Config) {
    super::alternative::set(config.listener_alternatives);
    // Only the search that holds a listener state reads the key set: leaving it alone elsewhere keeps runs of
    // other searches in the same process from changing it under one that does.
    if config.listener_state {
        super::merge::set_key_set(config.listener_key_set);
    }
}
