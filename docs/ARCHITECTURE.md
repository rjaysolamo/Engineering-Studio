# Architecture

Engineering Studio uses one shared Rust drawing engine with discipline-specific modules and two Dioxus application targets.

    apps/studio-desktop       Dioxus desktop shell
    apps/studio-web           Dioxus WebAssembly shell
    crates/studio-core        shared traits, types, Result<T>
    crates/studio-document    document model
    crates/studio-geometry    2D geometry
    crates/studio-measure     units and conversions
    crates/studio-constraints snapping and constraints
    crates/studio-render      rendering interfaces
    crates/studio-tools       drawing and editing tools
    crates/studio-history     undo and redo
    crates/studio-storage     project persistence
    crates/studio-export      export formats
    crates/studio-architecture architecture domain
    crates/studio-civil       civil engineering domain
    crates/studio-electrical  electrical engineering domain

## Dependency direction

- studio-core contains shared contracts and must not depend on application crates.
- Shared crates may depend on studio-core and lower-level shared crates.
- Discipline crates depend on shared contracts and geometry; they do not depend on Dioxus.
- Dioxus applications compose shared crates and discipline modules.
- KATANG is used by the UI layer for Rust-native styling and motion primitives.
- Engineering calculations and document state must not live in UI components.

Avoid circular dependencies. Add a crate only when it has a clear responsibility and useful boundary.

## Platform strategy

Desktop and web use the same document and engineering crates. Platform-specific file access and browser storage belong behind small adapters. The shared drawing model remains platform-independent.

## Initial scope

The first release focuses on precision 2D drafting: geometry, measurement, canvas interaction, document persistence, and basic exports. Advanced CAD, BIM, structural analysis, and code-compliance features are future work requiring separate technical validation.
