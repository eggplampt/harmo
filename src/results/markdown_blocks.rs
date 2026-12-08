//! Wraps rendered text in a titled subsection or in a collapsed block.

/// Puts a third-level header above the body.
pub fn subsection(title: &str, body: &str) -> String {
    format!("### {title}\n\n{body}")
}

/// Puts the body in a collapsed `<details>` block, with a blank line after the summary
/// so that the Markdown inside it renders.
pub fn details(summary: &str, body: &str) -> String {
    format!("<details>\n<summary>{summary}</summary>\n\n{body}\n</details>\n")
}

/// Turns a subsection into a collapsed block under its title, or returns the text as it is if it is not one.
pub fn collapse(section: &str) -> String {
    let Some(rest) = section.strip_prefix("### ") else {
        return section.to_string();
    };
    let (title, body) = rest.split_once("\n\n").unwrap_or((rest, ""));
    details(&title.replace('`', ""), body)
}

/// Finds the records with the given names, in the order of the names.
pub fn named<'a, T>(sets: &'a [T], names: &[&str], name: fn(&T) -> &str) -> Vec<&'a T> {
    names.iter().filter_map(|wanted| sets.iter().find(|s| name(s) == *wanted)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_a_blank_line_after_the_summary() {
        assert!(details("Title", "body\n").starts_with("<details>\n<summary>Title</summary>\n\nbody"));
    }

    #[test]
    fn leaves_a_blank_line_before_the_closing_tag() {
        assert!(details("Title", "body\n").ends_with("body\n\n</details>\n"));
    }

    #[test]
    fn finds_records_in_the_order_of_the_names() {
        assert_eq!(named(&["a", "b", "c"], &["c", "a"], |s| s), vec![&"c", &"a"]);
    }
}
