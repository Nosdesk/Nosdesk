//! Locations typed one per line, indented to nest:
//!
//! ```text
//! Level 1
//!   Reception
//!   Studio A
//! Level 2
//!   Comms room
//! ```
//!
//! A line indented further than the one above it sits inside it; a line
//! indented as far as an earlier one is that one's sibling. A tab counts as
//! four spaces, and a leading `-`, `*` or `•` bullet is dropped, so a list
//! pasted from a document reads the same. Blank lines are skipped.

/// The most lines one outline may hold.
pub const MAX_LINES: usize = 500;
/// How deep an outline may nest, counting its top level as 1.
pub const MAX_DEPTH: usize = 8;

/// One location of an outline and those inside it, in the order typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineNode {
    pub name: String,
    pub children: Vec<OutlineNode>,
}

/// Why an outline was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineError {
    /// No line with a name on it.
    Empty,
    /// More than [`MAX_LINES`] lines with names.
    TooManyLines,
    /// A line nests deeper than [`MAX_DEPTH`]; its number, from 1.
    TooDeep { line: usize },
}

fn indent_of(line: &str) -> usize {
    line.chars()
        .take_while(|c| c.is_whitespace())
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum()
}

fn name_of(line: &str) -> &str {
    let text = line.trim();
    for bullet in ['-', '*', '•'] {
        if let Some(rest) = text.strip_prefix(bullet) {
            // A bullet stands apart from the name ("- Studio"); "-1" is a
            // name.
            if rest.is_empty() || rest.starts_with(char::is_whitespace) {
                return rest.trim();
            }
        }
    }
    text
}

/// Read `text` as a forest of locations.
pub fn parse(text: &str) -> Result<Vec<OutlineNode>, OutlineError> {
    // Each named line as (its indent, its name, its number from 1).
    let lines: Vec<(usize, String, usize)> = text
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let name = name_of(line);
            (!name.is_empty()).then(|| (indent_of(line), name.to_string(), i + 1))
        })
        .collect();
    if lines.is_empty() {
        return Err(OutlineError::Empty);
    }
    if lines.len() > MAX_LINES {
        return Err(OutlineError::TooManyLines);
    }

    // Each line's level: how many earlier lines it sits inside.
    let mut indents: Vec<usize> = Vec::new();
    let mut levelled: Vec<(usize, String)> = Vec::with_capacity(lines.len());
    for (indent, name, number) in lines {
        while indents.last().is_some_and(|at| *at >= indent) {
            indents.pop();
        }
        if indents.len() >= MAX_DEPTH {
            return Err(OutlineError::TooDeep { line: number });
        }
        levelled.push((indents.len(), name));
        indents.push(indent);
    }
    let mut at = 0;
    Ok(build(&levelled, 0, &mut at))
}

/// The nodes at `level` from `lines[*at..]`, with their children, stopping
/// at the first line shallower than `level`.
fn build(lines: &[(usize, String)], level: usize, at: &mut usize) -> Vec<OutlineNode> {
    let mut nodes = Vec::new();
    while let Some((line_level, name)) = lines.get(*at) {
        if *line_level < level {
            break;
        }
        *at += 1;
        let children = build(lines, level + 1, at);
        nodes.push(OutlineNode {
            name: name.clone(),
            children,
        });
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(name: &str) -> OutlineNode {
        OutlineNode {
            name: name.into(),
            children: Vec::new(),
        }
    }

    fn with(name: &str, children: Vec<OutlineNode>) -> OutlineNode {
        OutlineNode {
            name: name.into(),
            children,
        }
    }

    #[test]
    fn indentation_nests_and_order_is_kept() {
        let text = "Level 1\n  Reception\n  Studio A\n    Desk 4\n\nLevel 2\n  Comms room\n";
        assert_eq!(
            parse(text),
            Ok(vec![
                with(
                    "Level 1",
                    vec![leaf("Reception"), with("Studio A", vec![leaf("Desk 4")])]
                ),
                with("Level 2", vec![leaf("Comms room")]),
            ])
        );
    }

    #[test]
    fn tabs_bullets_and_a_shallower_line_read_as_expected() {
        let text = "- Workshop\n\t- Bench\n\t- Loan shelf\n  * Quarantine\nStore";
        assert_eq!(
            parse(text),
            Ok(vec![
                with(
                    "Workshop",
                    vec![leaf("Bench"), leaf("Loan shelf"), leaf("Quarantine")]
                ),
                leaf("Store"),
            ])
        );
    }

    #[test]
    fn empty_long_and_deep_outlines_are_refused() {
        assert_eq!(parse(" \n\n - \n"), Err(OutlineError::Empty));
        assert_eq!(
            parse("-1"),
            Ok(vec![leaf("-1")]),
            "a dash with no space is a name"
        );
        let many = "Room\n".repeat(MAX_LINES + 1);
        assert_eq!(parse(&many), Err(OutlineError::TooManyLines));
        let deep: String = (0..=MAX_DEPTH)
            .map(|i| format!("{}L{i}\n", " ".repeat(i * 2)))
            .collect();
        assert_eq!(
            parse(&deep),
            Err(OutlineError::TooDeep {
                line: MAX_DEPTH + 1
            })
        );
        let fits: String = (0..MAX_DEPTH)
            .map(|i| format!("{}L{i}\n", " ".repeat(i * 2)))
            .collect();
        assert!(parse(&fits).is_ok());
    }
}
