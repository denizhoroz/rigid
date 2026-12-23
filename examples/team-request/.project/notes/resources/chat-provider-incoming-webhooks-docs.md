---
title: "Chat provider incoming webhooks docs"
kind: reference
summary: "Limits of the team chat's incoming webhooks: 1 message per second per channel, bursts of 5, 4000 characters per message."
author: "agent"
created_at: 2026-12-23T08:59:22Z
source: "pasted"
retrieved_at: 2026-12-23T08:59:43Z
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

- The rest of the docs page: only this passage was pasted, without the provider's name or the page's URL.
