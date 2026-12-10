# Contributing

Thanks for contributing to Engineering Studio. Keep changes focused, readable, tested, and aligned with the project architecture.

## Before changing code

1. Read README.md and the relevant documents in docs/.
2. Check existing modules and shared traits before adding new ones.
3. Keep each pull request focused.
4. Explain why a new dependency is needed before adding it.

## Workflow

1. Create a feature branch.
2. Make the smallest complete change.
3. Add or update tests for behavior changes.
4. Run all required checks.
5. Open a pull request with a summary, motivation, and test results.

## Required checks

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo check --workspace

## Code style

- Use pure Rust for application and domain implementation.
- Use Dioxus for UI and KATANG for styling primitives.
- Do not use unsafe code; the workspace forbids it.
- Use anyhow::Result<T> and the shared studio_core::Result<T> alias.
- Keep error handling straightforward; add context only when useful.
- Avoid custom error frameworks, unnecessary wrappers, and deeply nested abstractions.
- Put shared traits and shared types in studio-core.
- Prefer enums and types over stringly-typed state.
- Validate external input and reject non-finite or invalid dimensions.
- Avoid unwrap(), expect(), and panic-based control flow in production code.
- Keep functions small; remove unused code and dependencies.
- Document public APIs where behavior is not obvious.

## Pull request expectations

- Explain what changed and why.
- List tests and commands actually run.
- Include screenshots for meaningful UI changes.
- Call out file-format or compatibility changes.
- Do not claim engineering compliance, safety, or construction readiness without verified calculations and professional review.

## Commit messages

Use concise conventional-style messages, such as feat: add precision rectangle tool or fix: reject non-finite coordinates.
