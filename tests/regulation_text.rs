//! The three regulation sets against the stored text of the regulation
//! (FR-026).
//!
//! `tests/fixtures/ecfr/` holds the text as the eCFR publishes it. The
//! paragraphs and the words "Required" and "Addressable" are read from it. The
//! tables in `tests/fixtures/source-text/` put a quote of the paragraph beside
//! each clause and name the words by which its summary states the same duty.

mod regulation;
mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use regulation::Regulation;
use serde_json::Value;
use support::{clause_set_files, fixtures, package};

/// Where a set states its duties. Every summary of Part 820 only points to the
/// source, so its titles carry the subject.
#[derive(Clone, Copy)]
enum Stated {
    Title,
    Text,
}

struct Source {
    set: &'static str,
    file: &'static str,
    sections: &'static [&'static str],
    quotes: &'static str,
    stated: Stated,
}

const PART_11: Source = Source {
    set: "us-fda/21-cfr-11",
    file: "title-21-part-11.xml",
    sections: &[
        "11.10", "11.30", "11.50", "11.70", "11.100", "11.200", "11.300",
    ],
    quotes: "21-cfr-11.tsv",
    stated: Stated::Text,
};

const PART_820: Source = Source {
    set: "us-fda/21-cfr-820",
    file: "title-21-part-820.xml",
    sections: &["820.10", "820.35", "820.45"],
    quotes: "21-cfr-820.tsv",
    stated: Stated::Title,
};

const SECURITY_RULE: Source = Source {
    set: "us-hhs/45-cfr-164-subpart-c",
    file: "title-45-part-164-subpart-C.xml",
    // Of § 164.306, only the maintenance duty in paragraph (e) is a clause.
    sections: &[
        "164.306", "164.308", "164.310", "164.312", "164.314", "164.316",
    ],
    quotes: "45-cfr-164-subpart-c.tsv",
    stated: Stated::Text,
};

/// Part 11 paragraphs that have a second clause, for handwritten signatures
/// executed to electronic records (FR-003).
const ALSO_HANDWRITTEN: [&str; 3] = ["11.50(a)", "11.50(b)", "11.70"];

/// The paragraph of the regulation that the clause `id` cites.
fn paragraph_of(id: &str) -> &str {
    id.strip_suffix("-handwritten").unwrap_or(id)
}

const SOURCES: [&Source; 3] = [&PART_11, &PART_820, &SECURITY_RULE];

#[derive(Clone)]
struct Clause {
    id: String,
    /// The title or the text, in lower case.
    stated: String,
    style: Option<String>,
}

struct Row {
    id: String,
    quote: String,
    /// Each entry lists the forms that are accepted.
    words: Vec<Vec<String>>,
}

impl Row {
    fn missing_words(&self, stated: &str) -> Vec<String> {
        self.words
            .iter()
            .filter(|forms| !forms.iter().any(|form| stated.contains(form)))
            .map(|forms| forms.join("|"))
            .collect()
    }
}

impl Source {
    fn regulation(&self) -> Regulation {
        Regulation::read(self.file, self.sections)
    }

    fn clauses(&self) -> Vec<Clause> {
        let (file, _) = clause_set_files()
            .into_iter()
            .find(|(_, key)| key.split('@').next() == Some(self.set))
            .unwrap_or_else(|| panic!("no clause set {}", self.set));
        let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
        let set: Value = serde_json::from_str(&text).expect("clause set JSON");
        let field = match self.stated {
            Stated::Title => "title",
            Stated::Text => "text",
        };
        set["clauses"]
            .as_array()
            .expect("clauses")
            .iter()
            .map(|clause| Clause {
                id: clause["id"].as_str().expect("id").to_owned(),
                stated: clause[field].as_str().expect(field).to_lowercase(),
                style: clause["styles"]["implementation"]
                    .as_str()
                    .map(str::to_owned),
            })
            .collect()
    }

    fn rows(&self) -> Vec<Row> {
        let path = fixtures().join("source-text").join(self.quotes);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        text.lines()
            .skip(1)
            .map(|line| {
                let cells: Vec<&str> = line.split('\t').collect();
                let [id, quote, words] = cells[..] else {
                    panic!("{}: not three cells: {line}", self.quotes);
                };
                let words: Vec<Vec<String>> = words
                    .split(';')
                    .map(|forms| {
                        forms
                            .split('|')
                            .map(|form| form.trim().to_lowercase())
                            .collect()
                    })
                    .collect();
                assert!(
                    words.iter().flatten().all(|form| !form.is_empty()),
                    "{id}: empty words"
                );
                Row {
                    id: id.to_owned(),
                    quote: quote.to_owned(),
                    words,
                }
            })
            .collect()
    }
}

fn ids(clauses: &[Clause]) -> Vec<&str> {
    clauses.iter().map(|clause| clause.id.as_str()).collect()
}

/// The paragraphs of the Security Rule that are a standard or an
/// implementation specification, without § 164.314(b) on group health plans.
/// Where the word "Required" stands above a list, the list is meant.
fn standards_and_specifications(regulation: &Regulation) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    for paragraph in &regulation.paragraphs {
        let heading = paragraph.heading.as_str();
        let id = paragraph.id.as_str();
        if id.starts_with("164.314(b)") {
            continue;
        }
        if heading.starts_with("Implementation specifications (Required)") {
            found.extend(regulation.children(id));
        } else if ["Standard:", "(Required)", "(Addressable)"]
            .iter()
            .any(|mark| heading.contains(mark))
        {
            found.insert(id);
        }
    }
    found
}

fn style_errors(clauses: &[Clause], regulation: &Regulation) -> Vec<String> {
    clauses
        .iter()
        .filter_map(|clause| {
            // A standard carries neither word and must be met.
            let expected = regulation.label(&clause.id).unwrap_or("required");
            (clause.style.as_deref() != Some(expected))
                .then(|| format!("{}: {:?}, not {expected}", clause.id, clause.style))
        })
        .collect()
}

/// Whether the citation `id` is `above` or a paragraph below it. A plain prefix
/// would put § 11.300 under § 11.30.
fn within(id: &str, above: &str) -> bool {
    id.strip_prefix(above)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('('))
}

/// Why the quote of `row` does not stand at the paragraph `id` and only there.
fn quote_error(row: &Row, id: &str, others: &[Row], regulation: &Regulation) -> Option<String> {
    if row.quote.split_whitespace().count() < 3 {
        return Some(format!("{id}: the quote is too short"));
    }
    let id = paragraph_of(id);
    if regulation.paragraph(id).is_none() {
        return Some(format!("{id}: no such paragraph"));
    }
    if !regulation.text(id).contains(&row.quote) {
        return Some(format!("{id}: the paragraph does not say {:?}", row.quote));
    }
    others
        .iter()
        .map(|other| paragraph_of(&other.id))
        .filter(|other| !within(other, id) && !within(id, other))
        .find(|other| regulation.text(other).contains(&row.quote))
        .map(|other| format!("{id}: the quote also stands in {other}"))
}

/// The clauses whose summary lacks the words of their own paragraph.
fn duty_errors(clauses: &[Clause], rows: &[Row]) -> Vec<String> {
    clauses
        .iter()
        .zip(rows)
        .filter_map(|(clause, row)| {
            let missing = row.missing_words(&clause.stated);
            (!missing.is_empty())
                .then(|| format!("{}: no {missing:?} in {:?}", clause.id, clause.stated))
        })
        .collect()
}

#[test]
#[trace("FR-026-AC-1", "FR-003-AC-2")]
fn part_11_has_a_clause_for_each_paragraph() {
    let regulation = PART_11.regulation();
    let mut expected = Vec::new();
    for section in PART_11.sections {
        let paragraphs = regulation.children(section);
        if paragraphs.is_empty() {
            expected.push((*section).to_owned());
        }
        expected.extend(paragraphs.into_iter().map(str::to_owned));
    }
    let expected: Vec<String> = expected
        .into_iter()
        .flat_map(|id| {
            let second = ALSO_HANDWRITTEN
                .contains(&id.as_str())
                .then(|| format!("{id}-handwritten"));
            std::iter::once(id).chain(second)
        })
        .collect();
    assert_eq!(ids(&PART_11.clauses()), expected);
}

#[test]
#[trace("FR-026-AC-1", "FR-014-AC-2")]
fn part_820_has_a_clause_for_each_duty_of_the_manufacturer() {
    let regulation = PART_820.regulation();
    let mut expected = Vec::new();
    for section in PART_820.sections {
        for paragraph in regulation.children(section) {
            match paragraph {
                // The other regulations that a manufacturer must also follow.
                "820.10(b)" => expected.extend(regulation.children(paragraph)),
                // Enforcement, and marking records as confidential, which is allowed.
                "820.10(e)" | "820.35(d)" => {}
                _ => expected.push(paragraph),
            }
        }
    }
    assert_eq!(ids(&PART_820.clauses()), expected);
}

#[test]
#[trace("FR-026-AC-1", "FR-012-AC-2")]
fn the_security_rule_set_has_a_clause_for_each_standard_and_specification() {
    let regulation = SECURITY_RULE.regulation();
    let clauses = SECURITY_RULE.clauses();
    let mut expected = standards_and_specifications(&regulation);
    // § 164.308(b)(1) and (2) state one duty for two parties and are not marked
    // as a standard. The set has one clause for the two.
    assert_eq!(
        regulation
            .paragraph("164.308(b)(1)")
            .map(|paragraph| paragraph.heading.as_str()),
        Some("Business associate contracts and other arrangements.")
    );
    expected.insert("164.308(b)");
    // Of the general rules in § 164.306, only maintenance is a duty of its own.
    assert_eq!(
        regulation
            .paragraph("164.306(e)")
            .map(|paragraph| paragraph.heading.as_str()),
        Some("Maintenance.")
    );
    expected.insert("164.306(e)");
    assert_eq!(ids(&clauses).into_iter().collect::<BTreeSet<_>>(), expected);
    assert_eq!(clauses.len(), expected.len(), "a clause occurs twice");
}

#[test]
#[trace("FR-026-AC-2", "FR-012-AC-2")]
fn required_and_addressable_are_as_the_regulation_says() {
    let regulation = SECURITY_RULE.regulation();
    let clauses = SECURITY_RULE.clauses();
    assert_eq!(style_errors(&clauses, &regulation), Vec::<String>::new());
    for position in 0..clauses.len() {
        let mut changed = clauses.clone();
        let style = match changed[position].style.as_deref() {
            Some("required") => "addressable",
            _ => "required",
        };
        changed[position].style = Some(style.to_owned());
        assert_eq!(
            style_errors(&changed, &regulation).len(),
            1,
            "{} can become {style}",
            changed[position].id
        );
    }
}

#[test]
#[trace("FR-026-AC-3")]
fn each_clause_has_a_quote_that_stands_in_its_own_paragraph() {
    for source in SOURCES {
        let regulation = source.regulation();
        let rows = source.rows();
        let quoted: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(quoted, ids(&source.clauses()), "{}", source.quotes);
        let errors: Vec<String> = rows
            .iter()
            .filter_map(|row| quote_error(row, &row.id, &rows, &regulation))
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}

#[test]
#[trace("FR-026-AC-3")]
fn a_quote_is_refused_at_any_other_paragraph() {
    for source in SOURCES {
        let regulation = source.regulation();
        let rows = source.rows();
        for row in &rows {
            for other in rows
                .iter()
                .filter(|other| !within(paragraph_of(&row.id), paragraph_of(&other.id)))
            {
                assert!(
                    quote_error(row, &other.id, &rows, &regulation).is_some(),
                    "the quote of {} is accepted at {}",
                    row.id,
                    other.id
                );
            }
        }
    }
}

/// § 11.30 has these words too, and its number begins that of § 11.300.
#[test]
#[trace("FR-026-AC-3")]
fn a_quote_that_a_section_with_a_shorter_number_also_has_is_refused() {
    const SHARED: &str = "and, as appropriate,";
    let regulation = PART_11.regulation();
    let mut rows = PART_11.rows();
    let row = rows
        .iter_mut()
        .find(|row| row.id == "11.300(d)")
        .expect("row");
    SHARED.clone_into(&mut row.quote);
    assert!(regulation.text("11.300(d)").contains(SHARED));
    assert!(regulation.text("11.30").contains(SHARED));
    let row = rows.iter().find(|row| row.id == "11.300(d)").expect("row");
    let error = quote_error(row, &row.id, &rows, &regulation).expect("refused");
    assert!(error.ends_with("also stands in 11.30"), "{error}");
}

#[test]
#[trace("FR-026-AC-4")]
fn each_summary_states_the_duty_of_its_own_paragraph() {
    for source in SOURCES {
        let errors = duty_errors(&source.clauses(), &source.rows());
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}

#[test]
#[trace("FR-026-AC-4")]
fn two_exchanged_summaries_are_refused() {
    for source in SOURCES {
        let rows = source.rows();
        let clauses = source.clauses();
        for first in 0..clauses.len() {
            for second in first + 1..clauses.len() {
                assert!(
                    !rows[first]
                        .missing_words(&clauses[second].stated)
                        .is_empty()
                        || !rows[second]
                            .missing_words(&clauses[first].stated)
                            .is_empty(),
                    "{} and {} can exchange their summaries",
                    clauses[first].id,
                    clauses[second].id
                );
            }
        }
    }
}
