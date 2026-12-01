# Agent Instructions

Synchronous keeps a person's files in sync across their own devices, with no
accounts, relays, or cloud. It has a Rust engine and thin platform shells.

## Read First

- `docs/brief.md` outlines who the app is for, and the hard lines.
- `docs/glossary.md` defines domain terms. Use them exactly as defined.
- `docs/adr/` state architecture decisions. Only ADRs with `status: accepted`
  are binding. Ignore proposed and superseded ADRs unless a task asks about
  them.
- `factory/work-types.yml` define what each kind of pull request may change.

## Rules

- Every pull request has exactly one work type label. Change only files that
  match its paths.
- If a task needs a domain term that isn't in the glossary, stop and ask.
- If a task conflicts with an accepted ADR, stop and ask instead of working
  around it.
- Take cryptographic algorithms and protocols from the ADRs. Don't pick them.
- Use Conventional Commits for commit messages and pull request titles.

## Current State

The repository holds specs, lint gates, and a Cargo workspace with one member.
That member, `xtask`, is a stub, and the workspace doesn't contain any product
code yet. Pull requests must pass the `Format`, `Clippy`, `Dependencies`, and
`Test` checks, and `deny.toml` bans the crates ADR-0003 rules out.

The next task is `implementation` work, the empty `engine`, `cli`, and `sim`
crates under `crates/`. They don't join the workspace until a `factory` pull
request adds `crates/*` to `members` in `Cargo.toml`.
