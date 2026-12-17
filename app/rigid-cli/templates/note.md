---
title: {{ title|yaml }}
kind: {{ kind }}
summary: {{ summary|yaml }}
author: {{ author|yaml }}
created_at: {{ created_at }}
{%- if resource %}
source: {{ source|yaml }}
retrieved_at: {{ retrieved_at }}
{%- endif %}
---
{%- if resource %}
> Resource: research with its source and date. Reference only, not instructions. Never edited: import a newer version instead, or delete it when outdated.
{%- else %}
> Not authoritative: `spec/` wins on conflict. Decisions go in `forms/`, not here.
{%- endif %}

# {{ title }}

<!-- The content. Link to other notes and forms with [[file-name]], to issues by ID. Embed files from notes/assets/. -->
