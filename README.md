![Engineering Studio](assets/engineering-studio-logo.png)

# Engineering Studio

A cross-platform engineering drafting and layout application for Architecture, Civil Engineering, and Electrical Engineering.

Built with Rust, Dioxus for desktop and web interfaces, and KATANG for Rust-native styling.

## Workspace

- apps/studio-desktop — Dioxus drafting workspace with native `.estudio` project actions, entity selection/deletion, and undo/redo.
- apps/studio-web — Dioxus WebAssembly shell.
- crates/studio-core — shared traits, types, and Result alias.
- crates/studio-document — project and drawing document model.
- crates/studio-geometry — 2D geometry primitives.
- crates/studio-measure — real-world units and conversions.
- crates/studio-constraints — snapping and geometric constraints.
- crates/studio-render — rendering-facing interfaces.
- crates/studio-tools — drawing and editing tools.
- crates/studio-history — undo and redo.
- crates/studio-storage — native project persistence.
- crates/studio-export — drawing export.
- crates/studio-architecture — architecture domain.
- crates/studio-civil — civil engineering domain.
- crates/studio-electrical — electrical engineering domain.

## Engineering principles

- Pure Rust implementation.
- Dioxus for UI; KATANG for Rust-native styling.
- No unsafe code.
- Use anyhow::Result<T> through studio_core::Result<T>.
- Shared traits belong in studio-core.
- Prefer small, direct implementations over unnecessary abstractions.
- Validate user-provided geometry and dimensions.
- Keep engineering calculations separate from presentation.

## Development

See CONTRIBUTING.md and the documents in docs/.

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo check --workspace
