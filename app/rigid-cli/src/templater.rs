//! Renders the templates in [`crate::templates`] into file text. Each function fills in
//! the values its template needs, so commands only pass what the user gave.

use std::io::{self, ErrorKind};
use std::time::{SystemTime, UNIX_EPOCH};

use minijinja::syntax::SyntaxConfig;
use minijinja::{Environment, Value, context};

use crate::templates;
use crate::templates::form::LETTERS;

/// The text of a new `AGENTS.md`.
pub fn agents() -> String {
    format!(
        "{}
",
        templates::agents::TEMPLATE
    )
}

/// A new doc named `name`. Resources get kind `research` and the source fields.
pub fn doc(name: &str, resource: bool) -> io::Result<String> {
    render(
        templates::docs::TEMPLATE,
        context! {
            title => title_from(name),
            kind => if resource { "research" } else { "" },
            summary => "",
            author => "",
            created_at => now_utc(),
            resource => resource,
            source => "",
            retrieved_at => "",
        },
    )
}

/// A new form named `name`, with no questions yet.
pub fn form(name: &str, context: &str) -> io::Result<String> {
    render(
        templates::form::TEMPLATE,
        context! {
            title => title_from(name),
            created_at => now_utc(),
            context => context,
        },
    )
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
    let choices: Vec<Value> = letters
        .chars()
        .zip(choices)
        .map(|(letter, text)| {
            context! {
                letter => letter.to_string(),
                text => text,
                recommended => letter.to_string() == recommended,
            }
        })
        .collect();
    render(
        templates::form_question::TEMPLATE,
        context! {
            number => number,
            question => question,
            choices => choices,
            other => LETTERS[letters.len()..=letters.len()].to_string(),
        },
    )
}

/// Turns a doc or form name into a title: `auth-flow` gives `Auth flow`.
fn title_from(name: &str) -> String {
    let words = name.replace(['-', '_'], " ");
    let mut chars = words.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Renders `template` with `context`. In templates, `{{ x|yaml }}` writes a string safely as
/// a YAML value.
fn render(template: &str, context: Value) -> io::Result<String> {
    let mut environment = Environment::new();
    environment.add_filter("yaml", yaml);
    let syntax = SyntaxConfig::builder()
        .keep_trailing_newline(true)
        .build()
        .map_err(io::Error::other)?;
    environment.set_syntax(syntax);
    environment
        .render_str(template, context)
        .map_err(io::Error::other)
}

/// Returns an empty string unchanged (YAML null). Anything else is double-quoted, so values
/// like `Auth: flow` or `#app` stay strings.
fn yaml(value: String) -> String {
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
fn now_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since_epoch| since_epoch.as_secs());
    format_utc(seconds)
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
            "## 2. Which login?\n\n- **A.** Email\n- **B.** GitHub [R]\n- **C.** Other:\n\n\
             Answer:\n"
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
