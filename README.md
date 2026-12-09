# nerdhabit

_Where did the day go?_

A life tracker that cares about the whole day, not just the productive part.

## The idea

Most apps count your work and ignore the rest. But sleep, family time,
a comic on the train, an hour outside: that's your life too.

This app lets you log all of it, rate how it felt, and look back at the
real picture. No guilt, just what actually happened and what helped.

## What's inside

- **Daily score**: end a session or a day with "how was it?" Good, bad, or in between.
- **Track anything**: commute, reading, comics, social media, sleep, nature, family time, gym.
- **Insights**: sleep quality, body progress, where your time piled up, and the "oh, that actually helped" moments.
- **Tasks and planning**: a task manager and calendar in one place. Plan your
  day ahead of time, then see how the plan matched what really happened.
- **Plan ahead**: tasks and a calendar, so you can decide where your time goes before it's gone.
- **Focus timer**: a pomodoro clock with all the features you'd want.
- **Habits**: small things, repeated, made visible.
- **Projects**: follow long work from start to finish.
- **Play**: streaks, levels, and shared challenges or leaderboards (opt-in) (planning).
- **AI companion** _(paid)_: summarizes your life, spots patterns, and helps you plan ahead. More experiments later (planning).

## How it should feel

- **Progress, not pressure.** You score your own days. The app doesn't judge them.
- **Yours first.** Private by default. Sharing is always a choice.
- **Reality, gently.** It shows the truth and points to where small changes would help.

## Still figuring out

- How sync should work (local-first, with optional cloud?)
- How leaderboards can work without exposing anyone's data
- What the AI companion should and shouldn't do

## Status

Early idea. Things will change.

## Development

Requires Bun and Rust 1.94+. Install dependencies with `bun install`, then start the dev server with `bun run dev`.
Run `bun run check` to check the app and `bun run build` to create a production build.
Run the desktop app with `bun run tauri:dev` or package it with `bun run tauri:build`.
SQLite is managed in Rust with `rusqlite`. Regenerate typed commands with `bun run tauri:bindings`, then use `commands.databaseStatus()` from `#lib/bindings`.
