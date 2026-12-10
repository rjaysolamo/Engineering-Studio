# Engineering and Code Rules

## Rust

- Pure Rust implementation; do not add JavaScript, TypeScript, or Python application code.
- unsafe_code = "forbid" is enforced at workspace level.
- Use anyhow::Result<T> through studio_core::Result<T>.
- Keep error handling simple. Do not add custom error hierarchies or frameworks without a demonstrated need.
- Do not use unwrap() or expect() in production paths.
- Avoid panics for invalid user input.
- Prefer small functions, explicit types, and straightforward control flow.
- Do not add unused dependencies, dead code, or speculative abstractions.

## Shared contracts

Shared traits and types belong in studio-core. Check existing contracts before creating a new trait. Keep traits small and based on real use cases.

## Geometry and measurement

- Use millimeters as the default model unit.
- Keep world coordinates independent from screen pixels and zoom.
- Reject NaN and infinite coordinates and dimensions.
- Define and test conversion behavior.
- Never silently change real-world dimensions when zooming or exporting.

## UI

- Use Dioxus for desktop and web interfaces.
- Use KATANG for Rust-native style and motion primitives.
- Keep UI state separate from engineering document state.
- Do not put geometry or engineering calculations in UI components.

## Engineering responsibility

Drafting assistance is not engineering certification. Future structural, civil, or electrical calculations must state assumptions, be tested against trusted references, and be reviewed by qualified professionals before being presented as construction-ready or code-compliant.
