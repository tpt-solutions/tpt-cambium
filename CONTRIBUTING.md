# Contributing to TPT Cambium

Thanks for helping build a self-sufficient, community-owned stack. This document
explains how to get code into `tpt-cambium`.

## License

By contributing, you agree that your contributions are dual-licensed under
**MIT OR Apache-2.0**, matching the project. Add the SPDX header to every new
source file:

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
```

## Getting started

1. Read `README.md` and `spec.txt` (design doc, v0.4).
2. `git checkout -b my-change` from `main`.
3. Use `just` to build/test: `just check`, `just test`, `just fmt`, `just clippy`.
4. Open a PR against `main` using the PR template.

## Layering rule (CI-enforced)

This is the most important architectural constraint:

- **Domain crates** (`tpt-cambium-grid`, `-well`, `-garden`, `-forge`,
  `-clinic`, `-patch`) depend **only on `tpt-cambium-core`** — never on each
  other.
- Coordination/Foundation/Federation crates may depend on `tpt-cambium-core`
  and the Foundation crates, but must not create cycles.
- The daemon `tpt-cambium` composes everything in-process.

A CI job fails the build if a domain crate pulls in a sibling domain crate.
Keep organs independent so a minimal node can trim any of them with feature
flags.

## Code style

- `cargo fmt` (rustfmt default) — run `just fmt` before pushing.
- `cargo clippy --all-targets -- -D warnings` — zero warnings.
- Prefer `thiserror`/`anyhow` for error handling; no `unwrap()` in library code.
- Document public items.

## Offline-first discipline

- Model weights and Archive content stay **out of git** (content-addressed via
  `docs/MODEL_FETCH.md`).
- No code may depend on a live internet connection at runtime. Network access
  is only ever a best-effort federation link, never a hard requirement.

## Commit / PR hygiene

- Small, focused commits with clear messages.
- PRs must pass CI: build, test, clippy, fmt, `cargo-deny`, layering check.
- Link the relevant `todo.md` phase item.
