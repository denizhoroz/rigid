//! One question block of a form. Variables: `number`, `question`, `other` (the letter of
//! `Other:`) and `choices`, each with `letter`, `text` and `recommended`.

pub const TEMPLATE: &str = r#"## {{ number }}. {{ question }}

{% for choice in choices -%}
- **{{ choice.letter }}.** {{ choice.text }}{% if choice.recommended %} [R]{% endif %}
{% endfor -%}
- **{{ other }}.** Other:

Answer:
"#;
