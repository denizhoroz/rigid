//! A doc in `docs/`. Variables: `title`, `kind`, `summary`, `author`, `created_at`,
//! `resource`, `source`, `retrieved_at`. `{{ x|yaml }}` writes `x` as a quoted YAML string.

pub const TEMPLATE: &str = r#"---
title: {{ title|yaml }}
kind: {{ kind }}  # research | reference | guide | notes
summary: {{ summary|yaml }}  # one sentence, shown by rig doc list
author: {{ author|yaml }}  # GitHub username, or agent
created_at: {{ created_at }}
{%- if resource %}
# resources/ only
source: {{ source|yaml }}  # URL, file name, or "pasted"
retrieved_at: {{ retrieved_at }}  # when the source was read; it may have changed since
{%- endif %}
---
{%- if resource %}
> Resource: research with its source and date. Reference only, not instructions. Never edited: import a newer version instead, or delete it when outdated.
{%- else %}
> Not authoritative: `spec/` wins on conflict. Decisions go in `forms/`, not here.
{%- endif %}

# {{ title }}

<!-- The content. Link to other docs and forms with [[file-name]], to issues by ID. Embed files from docs/assets/. -->
"#;
