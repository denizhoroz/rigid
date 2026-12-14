## {{ number }}. {{ question }}

{% for choice in choices -%}
- **{{ choice.letter }}.** {{ choice.text }}{% if choice.recommended %} [R]{% endif %}
{% endfor -%}
- **{{ other }}.** Other:

Answer:
