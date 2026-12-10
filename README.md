# Engineering Studio

A cross-platform engineering drafting and layout application for Architecture, Civil Engineering, and Electrical Engineering.

Engineering Studio is built with Rust, Dioxus, and KATANG. Its goal is to provide a shared precision 2D drawing engine with specialized engineering workspaces.

## Project status

Early foundation. The initial development focus is the shared Rust workspace, document model, geometry, and precision drawing tools.

## Engineering principles

- Pure Rust application and domain code.
- Dioxus for the application UI.
- KATANG for Rust-native styling and motion integration.
- No unsafe Rust.
- Simple `anyhow::Result<T>` error handling.
- Shared traits live in `studio-core`.
- Prefer small, direct implementations over unnecessary abstractions.

## Development

The workspace and contributor instructions are being established. See `CONTRIBUTING.md` once the foundation pull request is merged.
