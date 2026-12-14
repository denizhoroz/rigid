//! A decision form in `forms/`, with no questions yet. Variables: `title`, `created_at`, `context`.

pub const TEMPLATE: &str = r#"---
title: {{ title|yaml }}
author: agent
created_at: {{ created_at }}
---
> Decision form. Answer each question by writing the letter of your choice after `Answer:`, or write your own after `Other:`. `[R]` marks the recommended choice. The agent applies the answers, then deletes this form.

## Context

{{ context }}
"#;

/// Letters for form choices; `Other:` takes the letter after the last choice.
pub const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
