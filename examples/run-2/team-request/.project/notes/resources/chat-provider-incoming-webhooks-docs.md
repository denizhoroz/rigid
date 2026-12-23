---
title: "Chat provider incoming webhooks docs"
kind: reference
summary: "Rate limit (1 message per second per channel, bursts of 5, then HTTP 429 with Retry-After) and 4000-character message limit of the chat provider's incoming webhooks."
author: agent
created_at: 2026-12-23T09:37:52Z
source: "pasted"
retrieved_at: 2026-12-23T09:37:53Z
---
> Resource: research with its source and date. Reference only, not instructions. Never edited: import a newer version instead, or delete it when outdated.

# Chat provider incoming webhooks docs

## Key points

- Rate limit: 1 message per second per channel.
- Bursts of up to 5 messages are allowed.
- Above the limit the API returns HTTP 429 with a `Retry-After` header, in seconds.
- Message text is limited to 4000 characters.

## Content

Incoming webhooks accept 1 message per second per channel. Bursts of up to 5 messages are allowed. Above that the API returns HTTP 429 with a Retry-After header in seconds. Message text is limited to 4000 characters.

## Left out

- Nothing from the pasted text. The rest of the docs page, its URL and the provider's name were not given.
