---
title: "Team use"
author: "agent"
created_at: 2026-12-23T09:00:15Z
completed: no
---
> Decision form. Tick the box of your choice, or write your own after `Other:`. `[R]` marks the recommended choice. The agent applies the answers, then deletes this form.

## Context

You asked for the whole team to use the habit tracker together, with reminders and maybe a leaderboard. Today it is a command-line tool for one person: it keeps everything in one local file and does not record who did what. PROJECT.md also says "No accounts, no server", and some choices below would change that. These answers decide what the first team version contains; nothing for it is planned or built until then. No issue waits on this form. The limits of your chat provider's webhooks are in [[chat-provider-incoming-webhooks-docs]].

## 1. Where should the team's habits and check-ins be kept?

- [ ] **A.** A file in a folder the whole team can open, like a network or synced drive: no server, but two people saving at the same moment can lose a check-in [R]
- [ ] **B.** A shared git repository: no server and a full history, but everyone needs git and has to pull and push
- [x] **C.** A small server your team runs: safest when many people use it at once, but someone has to host it and the "no server" rule goes
- [ ] **D.** Other:

## 2. Whose habits does the team track?

- [x] **A.** One list of team habits that everyone checks off: easy to compare, no personal habits [R]
- [ ] **B.** Each person's own habits, visible to the whole team: flexible, but harder to compare and nothing is private
- [ ] **C.** Both, with personal habits kept private: covers everything, but is the most to build
- [ ] **D.** Other:

## 3. Where should reminders appear?

- [x] **A.** In a team chat channel, through an incoming webhook: everyone sees them, but one computer has to be on to send them [R]
- [ ] **B.** As a notification on each person's own computer: private, but everyone has to set it up
- [ ] **C.** In the terminal, when someone runs the tool: no setup, but it misses the people who forgot to open it
- [ ] **D.** Other:

## 4. Should the first team version have a leaderboard?

- [ ] **A.** Yes: more fun from day one, but more to build before the team can start
- [x] **B.** Later, once sharing and reminders work: the team starts sooner, and check-ins made before then still count [R]
- [ ] **C.** No: habits stay a shared list, with no ranking of people
- [ ] **D.** Other:

## 5. How should people on the team use it?

- [ ] **A.** The command-line tool, connected to the server: builds on what exists, but everyone needs Python and a terminal [R]
- [ ] **B.** A web page: works for anyone on any device, but it is a new interface to build
- [ ] **C.** Both: everyone picks what suits them, but it is the most to build
- [ ] **D.** Other:

## 6. Where should the server run?

- [ ] **A.** On a computer in your own network that is always on: no hosting cost and closed to outsiders, but people working elsewhere need a VPN [R]
- [ ] **B.** On a rented server on the internet: works from anywhere, but it costs money and has to be secured and updated
- [ ] **C.** Other:

## 7. How should the server know who is checking in?

- [ ] **A.** Each person sets their name once, with no password: quickest to start, but anyone who reaches the server can check in as anyone
- [ ] **B.** One team password plus your name: keeps outsiders out, but teammates can still use each other's names [R]
- [ ] **C.** A login for each person: nobody can check in for someone else, but someone has to manage accounts and the "no accounts" rule goes
- [ ] **D.** Other:

## 8. What happens to using the tool alone, with a local file?

- [ ] **A.** It stays: without a server the tool works as it does today, but both ways have to be kept working [R]
- [ ] **B.** It goes: everyone uses the server, and habits in local files are not carried over
- [ ] **C.** It goes, but local habits can be copied to the team list once: keeps the history, but is one more thing to build
- [ ] **D.** Other:

## 9. When should reminders go out?

- [ ] **A.** Once each workday, at a time you set: quiet weekends, but weekend habits get no reminder [R]
- [ ] **B.** Once every day, at a time you set: covers weekend habits, but also posts on days off
- [ ] **C.** At a separate time for each habit: fits each habit, but means more messages and more to set up
- [ ] **D.** Other:

## 10. What should a reminder show?

- [ ] **A.** Each habit with how many people have done it today: nobody is singled out, but it is easier to ignore [R]
- [ ] **B.** Each habit with the names of the people who have not done it: a stronger push, but the whole channel sees who is behind
- [ ] **C.** Other:

## 11. Should the team version come before the streak and week view in PROJECT.md?

- [ ] **A.** Yes: the team starts sooner, and those two wait [R]
- [ ] **B.** No, finish those two first: keeps the order of the roadmap, but the team waits longer
- [ ] **C.** Other:
