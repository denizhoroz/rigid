//! Renders the templates in `templates/` (askama's default folder) into file text. askama
//! compiles them into the binary and checks them at build time.

use std::io::{self, ErrorKind};
use std::time::{SystemTime, UNIX_EPOCH};

use askama::Template;

/// Letters for form choices; `Other:` takes the letter after the last choice.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

#[derive(Template)]
#[template(path = "config.yaml", escape = "none")]
struct Config<'a> {
    name: &'a str,
    agent_files: &'a [&'a str],
}

#[derive(Template)]
#[template(path = "note.md")]
struct Note<'a> {
    title: String,
    kind: &'a str,
    summary: &'a str,
    author: &'a str,
    created_at: String,
    resource: bool,
    source: &'a str,
    retrieved_at: &'a str,
}

#[derive(Template)]
#[template(path = "form.md")]
struct Form<'a> {
    title: String,
    author: &'a str,
    created_at: String,
    context: &'a str,
}

#[derive(Template)]
#[template(path = "issue.md")]
struct Issue<'a> {
    id: &'a str,
    title: &'a str,
    kind: &'a str,
    priority: &'a str,
    author: &'a str,
    created_at: String,
}

#[derive(Template)]
#[template(path = "form-question.md")]
struct FormQuestion<'a> {
    number: usize,
    question: &'a str,
    choices: Vec<Choice<'a>>,
    other: char,
}

#[derive(Template)]
#[template(path = "roadmap.md")]
struct Roadmap;

#[derive(Template)]
#[template(path = "milestone.md")]
struct Milestone<'a> {
    name: &'a str,
}

/// A new phase. Empty text fields get the template's placeholder text.
#[derive(Template)]
#[template(path = "phase.md")]
pub struct Phase<'a> {
    pub number: usize,
    pub name: &'a str,
    pub description: &'a str,
    pub goal: &'a str,
    pub depends: &'a str,
    pub end_milestones: &'a str,
}

/// A new feature. Empty text fields get the template's placeholder text.
#[derive(Template)]
#[template(path = "feature.md")]
pub struct Feature<'a> {
    pub phase: usize,
    pub number: usize,
    pub name: &'a str,
    pub description: &'a str,
    pub depends: &'a str,
    pub milestone: &'a str,
}

struct Choice<'a> {
    letter: char,
    text: &'a str,
    recommended: bool,
}

/// Filters the templates can use, found by askama under this name.
mod filters {
    /// `{{ x|yaml }}` writes `x` safely as a YAML value.
    #[askama::filter_fn]
    pub fn yaml(value: impl ToString, _: &dyn askama::Values) -> askama::Result<String> {
        Ok(super::yaml(value.to_string()))
    }
}

/// A new `config.yaml` for the project named `name`, listing the agent files rig writes.
pub fn config(name: &str, agent_files: &[&str]) -> io::Result<String> {
    render(&Config { name, agent_files })
}

/// A new `ROADMAP.md`: only the legend and the `# Status` and `# Phases` headings. `rig map`
/// adds the current phase, milestones, phases and features.
pub fn roadmap() -> io::Result<String> {
    render(&Roadmap)
}

/// One `- [ ] <name>` milestone line.
pub fn milestone(name: &str) -> io::Result<String> {
    render(&Milestone { name })
}

/// One phase block, ending with its `### Features` heading.
pub fn phase(mut phase: Phase) -> io::Result<String> {
    phase.description = or(phase.description, "Phase description");
    phase.goal = or(phase.goal, "Phase goal");
    phase.depends = or(phase.depends, "None");
    phase.end_milestones = or(phase.end_milestones, "None");
    render(&phase)
}

/// One feature block.
pub fn feature(mut feature: Feature) -> io::Result<String> {
    feature.description = or(feature.description, "Feature description");
    feature.depends = or(feature.depends, "None");
    feature.milestone = or(feature.milestone, "None");
    render(&feature)
}

/// `value`, or `placeholder` when `value` is empty.
fn or<'a>(value: &'a str, placeholder: &'a str) -> &'a str {
    if value.is_empty() { placeholder } else { value }
}

/// A new note named `name`. Resources get kind `research` and the source fields.
pub fn note(name: &str, resource: bool) -> io::Result<String> {
    render(&Note {
        title: title_from(name),
        kind: if resource { "research" } else { "" },
        summary: "",
        author: "",
        created_at: now_utc(),
        resource,
        source: "",
        retrieved_at: "",
    })
}

/// A new form named `name`, with no questions yet.
pub fn form(name: &str, context: &str, author: &str) -> io::Result<String> {
    render(&Form {
        title: title_from(name),
        author,
        created_at: now_utc(),
        context,
    })
}

/// A new issue. `kind` is task, bug or feature, and decides the sections.
pub fn issue(
    id: &str,
    title: &str,
    kind: &str,
    priority: &str,
    author: &str,
) -> io::Result<String> {
    render(&Issue {
        id,
        title,
        kind,
        priority,
        author,
        created_at: now_utc_millis(),
    })
}

/// One question block. Choices get letters A, B, C...; `Other:` gets the next one.
pub fn form_question(
    number: usize,
    question: &str,
    choices: &[String],
    recommended: &str,
) -> io::Result<String> {
    if choices.len() < 2 || choices.len() >= LETTERS.len() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!(
                "give 2 to {} choices; Other: is added for you",
                LETTERS.len() - 1
            ),
        ));
    }
    // A line break would let the text add fake questions or ticked choices to the form.
    let question = crate::workspace::one_line("question", question)?;
    let choices = choices
        .iter()
        .map(|choice| crate::workspace::one_line("choice", choice))
        .collect::<io::Result<Vec<&str>>>()?;
    if choices.iter().any(|choice| choice.ends_with("[R]")) {
        return Err(crate::workspace::invalid(
            "a choice cannot end in [R]; --recommended adds that mark",
        ));
    }
    let recommended = recommended.to_ascii_uppercase();
    let letters = &LETTERS[..choices.len()];
    if recommended.len() != 1 || !letters.contains(recommended.as_str()) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!(
                "--recommended must be one of the choice letters A to {}",
                &letters[letters.len() - 1..]
            ),
        ));
    }
    let other = LETTERS.as_bytes()[choices.len()] as char;
    render(&FormQuestion {
        number,
        question,
        choices: letters
            .chars()
            .zip(choices)
            .map(|(letter, text)| Choice {
                letter,
                text,
                recommended: recommended.starts_with(letter),
            })
            .collect(),
        other,
    })
}

/// Renders a template. askama drops the file's last newline, so it is put back. Line endings
/// become `\n`, because a template file checked out or saved on Windows may have `\r\n`.
fn render(template: &impl Template) -> io::Result<String> {
    let text = template.render().map_err(io::Error::other)?;
    Ok(format!("{}\n", text.trim_end_matches('\r')).replace("\r\n", "\n"))
}

/// Turns a note or form name into a title: `-` and `_` become spaces, the first letter a capital.
fn title_from(name: &str) -> String {
    let words = name.replace(['-', '_'], " ");
    let mut chars = words.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Returns an empty string unchanged (YAML null). Anything else is double-quoted, so values
/// like `Auth: flow` or `#app` stay strings.
pub fn yaml(value: String) -> String {
    if value.is_empty() {
        return value;
    }
    let mut quoted = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04x}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// Returns the current time as `2026-12-04T10:15:00Z`.
pub fn now_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since_epoch| since_epoch.as_secs());
    format_utc(seconds)
}

/// Like [`now_utc`] with milliseconds, so issues made right after each other keep their order.
fn now_utc_millis() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = format_utc(now.as_secs());
    let millis = now.subsec_millis();
    format!("{}.{millis:03}Z", seconds.trim_end_matches('Z'))
}

/// Formats seconds since 1970-01-01 as a UTC timestamp.
fn format_utc(seconds: u64) -> String {
    // Days to civil date, from Howard Hinnant's algorithm:
    // http://howardhinnant.github.io/date_algorithms.html
    let days_since_march_0000 = (seconds / 86_400) as i64 + 719_468;
    let era = days_since_march_0000.div_euclid(146_097);
    let day_of_era = days_since_march_0000.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let second_of_day = seconds % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        second_of_day / 3_600,
        second_of_day % 3_600 / 60,
        second_of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_from_names() {
        assert_eq!(title_from("auth-flow"), "Auth flow");
        assert_eq!(title_from("oauth_rfc-6749"), "Oauth rfc 6749");
    }

    #[test]
    fn question_block_letters_choices_and_marks_recommended() {
        let choices = ["Email".to_string(), "GitHub".to_string()];
        let block = form_question(2, "Which login?", &choices, "b").unwrap();
        assert_eq!(
            block,
            "## 2. Which login?\n\n- [ ] **A.** Email\n- [ ] **B.** GitHub [R]\n\
             - [ ] **C.** Other:\n"
        );
        assert!(
            form_question(1, "Q", &choices, "C").is_err(),
            "C is Other, not a choice"
        );
        assert!(
            form_question(1, "Q", &choices[..1], "A").is_err(),
            "one choice is too few"
        );
    }

    #[test]
    fn new_roadmap_has_no_examples() {
        let text = roadmap().unwrap();
        assert!(text.find("# Status").unwrap() < text.find("# Phases").unwrap());
        for example in ["## ", "**Current Phase:**", "Phase name"] {
            assert!(!text.contains(example), "{example:?} in:\n{text}");
        }
    }

    #[test]
    fn utc_dates() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(951_868_798), "2000-02-29T23:59:58Z");
        assert_eq!(format_utc(1_796_379_300), "2026-12-04T10:15:00Z");
    }

    #[test]
    fn yaml_values_survive_a_round_trip() {
        for value in [
            "Auth: flow",
            "#app",
            "true",
            "say \"hi\" \\ bye",
            "two\nlines",
        ] {
            let parsed: String = yaml_serde::from_str(&yaml(value.to_string())).unwrap();
            assert_eq!(parsed, value);
        }
        assert_eq!(yaml(String::new()), "");
    }
}
