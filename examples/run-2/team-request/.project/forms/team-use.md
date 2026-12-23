---
title: "Team use"
author: "agent"
created_at: 2026-12-23T09:39:01Z
completed: no
---
> Decision form. Tick the box of your choice, or write your own after `Other:` or below it. `[R]` marks the recommended choice. The agent applies the answers, then deletes this form.

## Context

You asked for your whole team to use the habit tracker together, with reminders and maybe a leaderboard. Today it is a command-line script for one person that saves to one local file, and `PROJECT.md` says "No accounts, no server". Question 1 decides whether that line can stay. The chat limits you pasted are in [[chat-provider-incoming-webhooks-docs]] and matter only if reminders go to chat. Nothing for the team is built or planned yet: your answers become the features on the roadmap. A second, shorter round follows, for example about what sends the reminders each day and how people say who they are.

## 1. Where is the team's habit data kept?

- [ ] **A.** One file per person in a folder you all share, like a synced drive: no server or accounts, but anyone with the folder can change any file [R]
- [x] **B.** A small server you run: one live copy for everyone, but someone has to host it and people have to sign in
- [ ] **C.** An online database service: nothing to host, but an outside company holds the data and people have to sign in
- [ ] **D.** Other:

## 2. Does the team share one list of habits?

- [ ] **A.** No, each person has their own habits: works like today, but scores compare different habits [R]
- [x] **B.** Yes, one list for everyone: scores compare the same thing, but nobody can add a personal habit
- [ ] **C.** Both, a team list plus personal habits: most flexible, and the most to build
- [ ] **D.** Other:

## 3. Where do reminders appear?

- [x] **A.** In one team chat channel, through an incoming webhook: one setup for everyone, but the whole team sees who still has habits open [R]
- [ ] **B.** On each person's own computer: private, but everyone has to set it up and the computer must be on
- [ ] **C.** By email: private, but needs a mail account to send from and is easy to miss
- [ ] **D.** Other:

## 4. What does the leaderboard rank people by?

- [ ] **A.** Share of their habits done this week: fair with different numbers of habits, starts fresh every Monday [R]
- [ ] **B.** Longest current streak: rewards consistency, but one missed day drops you to the bottom
- [ ] **C.** Total days done: simple, but whoever started first stays ahead
- [x] **D.** No leaderboard in the first version: less to build, and no pressure on the team
- [ ] **E.** Other:

## 5. Use these defaults: everyone uses the command line, as today; one reminder a day at 16:00, only for habits not done yet; the leaderboard shows names and scores, not which habits?

- [x] **A.** Yes [R]
- [ ] **B.** No, ask me each one
- [ ] **C.** Other:

## 6. How do people sign in?

- [ ] **A.** A personal key you give each person: they enter it once on their computer, and you can cancel it, but you have to create one for everybody [R]
- [ ] **B.** A name and password: familiar, but more to build, and someone has to reset forgotten passwords
- [ ] **C.** One team password, then they type their name: quickest to set up, but anyone can mark habits done for someone else
- [ ] **D.** Other:

## 7. Where does the server run?

- [ ] **A.** On a computer in your own network: free and not reachable by outsiders, but it has to stay on, and people elsewhere need a VPN [R]
- [ ] **B.** On a rented server on the internet: works from anywhere, but costs money every month and needs an encrypted connection set up and kept up to date
- [ ] **C.** Other:

## 8. Which chat provider do the reminders go to? The limits you pasted look most like Slack's.

- [ ] **A.** Slack [R]
- [ ] **B.** Microsoft Teams
- [ ] **C.** Discord
- [ ] **D.** Other:

## 9. Who can add habits to the team's list?

- [ ] **A.** Everyone: nobody has to wait, but any new habit counts for the whole team [R]
- [ ] **B.** Only you or people you choose: the list stays tidy, but others have to ask
- [ ] **C.** Other:

## 10. Use these defaults: streaks and the week view are built first, then the team version; the team list starts empty, and habits people track today are not copied; reminders go out at 16:00 on the server's clock, weekends too; a reminder names each person and their open habits, and none is sent when everyone is done; nothing works while the server is off?

- [ ] **A.** Yes [R]
- [ ] **B.** No, ask me each one
- [ ] **C.** Other:
