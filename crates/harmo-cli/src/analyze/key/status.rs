//! The line that `analyze` prints under a span whose key is open between two keys.

use harmo::engine::trace::difference::RuleDifference;
use harmo::output::key::status::KeyStatusOutput;

/// The most rules named on each side of the line.
const RULES_PER_KEY: usize = 3;

/// Describes an open key for a student: the rivalry, the two readings, their score gap,
/// where they part, and the rules that favour each key, naming first the key of the span's reading.
/// Returns `None` when the key is settled.
pub fn key_status_line(status: &KeyStatusOutput, span_key: &str) -> Option<String> {
    let rival = status.rival.as_ref().filter(|_| status.open)?;
    let (leader, other) = ((&status.leading_reading, 1.0), (&rival.reading, -1.0));
    let sides = if rival.key == span_key { [other, leader] } else { [leader, other] };
    let since = rival.parted_measure.as_ref().map(|m| format!(" since m{m}")).unwrap_or_default();
    let mut line = format!(
        "key open, {}: {} in {}, or {} in {} ({:.1} apart{since})",
        rival.rivalry.name(),
        sides[0].0.figure,
        sides[0].0.key,
        sides[1].0.figure,
        sides[1].0.key,
        rival.score_gap,
    );
    for (reading, sign) in sides {
        if let Some(rules) = favouring_rules(&rival.evidence, sign) {
            line += &format!("; for {}: {rules}", reading.key);
        }
    }
    Some(line)
}

/// Lists the largest rules whose difference has the sign of `sign`, or `None` when there are none.
fn favouring_rules(evidence: &[RuleDifference], sign: f32) -> Option<String> {
    let rules: Vec<String> = evidence
        .iter()
        .filter(|d| d.amount * sign > 0.0)
        .take(RULES_PER_KEY)
        .map(|d| format!("{} {:.2}", d.rule, d.amount.abs()))
        .collect();
    (!rules.is_empty()).then(|| rules.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::engine::model::Category;
    use harmo::offers::key_status::KeyRivalry;
    use harmo::output::analysis::ReadingOutput;
    use harmo::output::key::status::RivalKeyOutput;

    fn reading(key: &str, figure: &str) -> ReadingOutput {
        ReadingOutput {
            key: key.into(),
            figure: figure.into(),
            chord: "C".into(),
            degree: "V".into(),
            secondary: None,
            quality: "",
            inversion: 0,
            root: "C".into(),
            category: Category::Diatonic,
        }
    }

    fn difference(rule: &'static str, amount: f32) -> RuleDifference {
        RuleDifference { rule, amount }
    }

    fn status(open: bool, evidence: Vec<RuleDifference>) -> KeyStatusOutput {
        let rival = RivalKeyOutput {
            key: "C".into(),
            reading: reading("C", "V7"),
            score_gap: 0.04,
            rivalry: KeyRivalry::Scope,
            parted: Some(39.0),
            parted_measure: Some("14".into()),
            evidence,
        };
        KeyStatusOutput {
            open,
            leading_key: "G".into(),
            leading_reading: reading("G", "V7/IV"),
            rival: Some(rival),
        }
    }

    #[test]
    fn an_open_key_names_the_rivalry_both_readings_and_the_rules_for_each_key() {
        let evidence = vec![difference("key.modulation", 1.0), difference("key.segment_profile", -0.314)];
        assert_eq!(
            key_status_line(&status(true, evidence), "G").unwrap(),
            "key open, tonicization or modulation: V7/IV in G, or V7 in C (0.0 apart since m14); \
             for G: key.modulation 1.00; for C: key.segment_profile 0.31"
        );
    }

    #[test]
    fn the_key_of_the_span_reading_comes_first() {
        let evidence = vec![difference("key.modulation", 1.0), difference("key.segment_profile", -0.314)];
        assert_eq!(
            key_status_line(&status(true, evidence), "C").unwrap(),
            "key open, tonicization or modulation: V7 in C, or V7/IV in G (0.0 apart since m14); \
             for C: key.segment_profile 0.31; for G: key.modulation 1.00"
        );
    }

    #[test]
    fn a_settled_key_has_no_line() {
        assert!(key_status_line(&status(false, vec![]), "G").is_none());
    }

    #[test]
    fn an_open_key_without_a_rival_has_no_line() {
        let status = KeyStatusOutput { rival: None, ..status(true, vec![]) };
        assert!(key_status_line(&status, "G").is_none());
    }

    #[test]
    fn each_key_names_at_most_three_rules() {
        let evidence = (0..5).map(|n| difference("key.modulation", 1.0 - n as f32 / 10.0)).collect();
        assert_eq!(
            key_status_line(&status(true, evidence), "G").unwrap().matches("key.modulation").count(),
            3
        );
    }

    #[test]
    fn a_key_with_no_rule_in_its_favour_is_left_out() {
        let evidence = vec![difference("key.modulation", 1.0)];
        assert!(!key_status_line(&status(true, evidence), "G").unwrap().contains("for C"));
    }
}
