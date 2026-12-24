//! Read the stored eCFR text and find the paragraph a clause ID names.
//!
//! The eCFR writes every paragraph of a section as a sibling. Its place in the
//! section follows only from the designators in front of the text, such as
//! `(3)(i)`, so this module counts them.

use std::fs;

use roxmltree::{Document, Node};

use crate::support::fixtures;

/// Marks the start and the end of italic text in a flattened paragraph.
const ITALIC: char = '\u{1}';
const UPRIGHT: char = '\u{2}';

/// One paragraph of the regulation, or the opening text of a section.
#[derive(Debug)]
pub struct Paragraph {
    /// The citation, such as `164.308(a)(1)(ii)(A)`.
    pub id: String,
    /// The italic words in front of the text.
    pub heading: String,
    /// The heading and the text.
    pub text: String,
}

/// Selected sections of one stored part, in the order of the regulation.
pub struct Regulation {
    pub paragraphs: Vec<Paragraph>,
}

/// The citation one level up, or `None` for a section.
fn parent(id: &str) -> Option<&str> {
    id.rfind('(').map(|open| &id[..open])
}

/// The place of `label` in the sequence that numbers paragraphs of `depth`.
fn ordinal(label: &str, depth: usize) -> Option<usize> {
    const ROMAN: [&str; 10] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x"];
    let letter = |first: u8, last: u8| match label.as_bytes() {
        [byte] if (first..=last).contains(byte) => Some(usize::from(byte - first) + 1),
        _ => None,
    };
    match depth {
        1 => letter(b'a', b'z'),
        2 => label.parse().ok(),
        3 => ROMAN
            .iter()
            .position(|roman| *roman == label)
            .map(|at| at + 1),
        4 => letter(b'A', b'Z'),
        _ => None,
    }
}

/// The designator in front of `text` and what follows it.
fn designator(text: &str) -> Option<(&str, &str)> {
    let (label, rest) = text.strip_prefix('(')?.split_once(')')?;
    (1..=4)
        .any(|depth| ordinal(label, depth).is_some())
        .then_some((label, rest))
}

/// The open designators, one per level, of the paragraph being read.
#[derive(Default)]
struct Place(Vec<String>);

impl Place {
    /// Move to the paragraph `label`: the first one of the next level, or the
    /// one that follows at a level already open.
    fn enter(&mut self, label: &str) -> bool {
        for depth in (1..=self.0.len() + 1).rev() {
            let expected = match self.0.get(depth - 1) {
                Some(open) => ordinal(open, depth).map(|at| at + 1),
                None => Some(1),
            };
            if expected.is_some() && ordinal(label, depth) == expected {
                self.0.truncate(depth - 1);
                self.0.push(label.to_owned());
                return true;
            }
        }
        false
    }

    fn citation(&self, section: &str) -> String {
        self.0
            .iter()
            .fold(section.to_owned(), |id, label| format!("{id}({label})"))
    }
}

fn flatten(node: Node, out: &mut String) {
    for child in node.children() {
        if let Some(text) = child.text().filter(|_| child.is_text()) {
            out.push_str(text);
        } else if child.has_tag_name("I") {
            out.push(ITALIC);
            flatten(child, out);
            out.push(UPRIGHT);
        } else {
            flatten(child, out);
        }
    }
}

/// `text` without the italic marks, with single spaces.
fn plain(text: &str) -> String {
    let upright = text.replace([ITALIC, UPRIGHT], "");
    upright.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn read_section(section: &str, node: Node, out: &mut Vec<Paragraph>) {
    let mut place = Place::default();
    out.push(Paragraph {
        id: section.to_owned(),
        heading: String::new(),
        text: String::new(),
    });
    for block in node.children().filter(|child| child.has_tag_name("P")) {
        let mut flat = String::new();
        flatten(block, &mut flat);
        let mut rest = flat.trim();
        let mut continues = false;
        loop {
            let mut entered = false;
            while let Some((label, after)) = designator(rest) {
                assert!(
                    place.enter(label),
                    "{section}: ({label}) follows {:?}",
                    place.0
                );
                out.push(Paragraph {
                    id: place.citation(section),
                    heading: String::new(),
                    text: String::new(),
                });
                rest = after.trim_start();
                entered = true;
            }
            assert!(entered || !continues, "{section}: no designator: {rest}");
            let current = out.last_mut().expect("the section comes first");
            let heading = rest
                .strip_prefix(ITALIC)
                .and_then(|italic| italic.split_once(UPRIGHT))
                .filter(|_| entered);
            // A heading can be followed by the first paragraph of the next level.
            let nested = heading.and_then(|(_, after)| {
                let after = after.trim_start_matches([' ', '—']);
                designator(after).map(|_| after)
            });
            if let Some((heading, _)) = heading {
                current.heading = plain(heading);
            }
            let own = nested.map_or(rest, |nested| &rest[..rest.len() - nested.len()]);
            current.text = plain(&format!("{} {own}", current.text));
            match nested {
                Some(nested) => rest = nested,
                None => break,
            }
            continues = true;
        }
    }
}

impl Regulation {
    /// Read `sections` of `tests/fixtures/ecfr/<file>`.
    pub fn read(file: &str, sections: &[&str]) -> Regulation {
        let path = fixtures().join("ecfr").join(file);
        let xml = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let document = Document::parse(&xml).unwrap_or_else(|e| panic!("{file}: {e}"));
        let mut paragraphs = Vec::new();
        for section in sections {
            let node = document
                .descendants()
                .find(|node| {
                    node.attribute("TYPE") == Some("SECTION")
                        && node.attribute("N") == Some(*section)
                })
                .unwrap_or_else(|| panic!("{file}: no section {section}"));
            read_section(section, node, &mut paragraphs);
        }
        Regulation { paragraphs }
    }

    pub fn paragraph(&self, id: &str) -> Option<&Paragraph> {
        self.paragraphs.iter().find(|paragraph| paragraph.id == id)
    }

    /// The citations one level below `id`, in order.
    pub fn children(&self, id: &str) -> Vec<&str> {
        self.paragraphs
            .iter()
            .map(|paragraph| paragraph.id.as_str())
            .filter(|child| parent(child) == Some(id))
            .collect()
    }

    /// The text of `id` and of every paragraph below it.
    pub fn text(&self, id: &str) -> String {
        let below = format!("{id}(");
        self.paragraphs
            .iter()
            .filter(|paragraph| paragraph.id == id || paragraph.id.starts_with(&below))
            .map(|paragraph| paragraph.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// `required` or `addressable` as the heading of `id`, or of the nearest
    /// paragraph above it, says; `None` when no heading says either.
    pub fn label(&self, id: &str) -> Option<&'static str> {
        let heading = self.paragraph(id).map_or("", |own| own.heading.as_str());
        if heading.contains("(Required)") {
            Some("required")
        } else if heading.contains("(Addressable)") {
            Some("addressable")
        } else {
            parent(id).and_then(|above| self.label(above))
        }
    }
}
