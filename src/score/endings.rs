//! Reads the first and later endings of repeats from a MusicXML part.

use super::model::{LaterEnding, Measure};
use roxmltree::Node;

/// Returns the later endings that the part's measures begin, given the measures' times.
/// An ending numbered 1 (alone or with others, as in "1, 2") is a first ending; any other ending is a
/// later ending of the repeat whose first ending came last before it.
pub fn later_endings(part: Node, measures: &[Measure]) -> Vec<LaterEnding> {
    let mut found = Vec::new();
    let mut first_start = None;
    let starts = part.children().filter(|n| n.has_tag_name("measure")).enumerate();
    for (index, number) in starts.filter_map(|(index, m)| ending_number(m).map(|number| (index, number))) {
        let Some(start) = measures.get(index).map(|m| m.start) else { continue };
        if is_first(&number) {
            first_start = Some(start);
        } else if let Some(first_start) = first_start.filter(|&first| first < start) {
            found.push(LaterEnding { first_start, start });
        }
    }
    found
}

/// Returns the number of the ending that the measure begins, if it begins one.
fn ending_number(measure: Node) -> Option<String> {
    let barlines = measure.children().filter(|n| n.has_tag_name("barline"));
    let endings = barlines.flat_map(|barline| barline.children().filter(|n| n.has_tag_name("ending")));
    let start = endings.into_iter().find(|ending| ending.attribute("type") == Some("start"))?;
    Some(start.attribute("number").unwrap_or("").to_string())
}

fn is_first(number: &str) -> bool {
    number.split([',', ' ', '.']).any(|part| part.trim() == "1")
}

#[cfg(test)]
mod tests {
    use crate::score::musicxml::parse_musicxml;

    const NOTE: &str = "<note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration></note>";

    /// Returns the (first start, start) of the later endings of a part with the given ending numbers by bar.
    fn later_endings(numbers: &[Option<&str>]) -> Vec<(f64, f64)> {
        let bar = |(index, number): (usize, &Option<&str>)| {
            let ending = number.map_or(String::new(), |n| {
                format!(r#"<barline location="left"><ending number="{n}" type="start"/></barline>"#)
            });
            let attributes =
                if index == 0 { "<attributes><divisions>1</divisions></attributes>" } else { "" };
            format!(r#"<measure number="{index}">{ending}{attributes}{NOTE}</measure>"#)
        };
        let bars: String = numbers.iter().enumerate().map(bar).collect();
        let text = format!(r#"<score-partwise><part id="P1">{bars}</part></score-partwise>"#);
        parse_musicxml(&text).unwrap().later_endings.iter().map(|e| (e.first_start, e.start)).collect()
    }

    #[test]
    fn a_second_ending_follows_the_music_before_the_first() {
        assert_eq!(later_endings(&[None, Some("1"), Some("2")]), vec![(4.0, 8.0)]);
    }

    #[test]
    fn a_third_ending_follows_the_music_before_the_first() {
        assert_eq!(later_endings(&[Some("1"), Some("2"), Some("3")]), vec![(0.0, 4.0), (0.0, 8.0)]);
    }

    #[test]
    fn an_ending_for_the_first_two_passes_is_a_first_ending() {
        assert_eq!(later_endings(&[Some("1, 2"), Some("3")]), vec![(0.0, 4.0)]);
    }

    #[test]
    fn a_second_ending_without_a_first_is_ignored() {
        assert_eq!(later_endings(&[None, Some("2")]), vec![]);
    }
}
