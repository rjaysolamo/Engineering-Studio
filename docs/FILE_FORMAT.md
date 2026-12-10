# Native Project File Format

## Extension

The native project extension is .estudio.

## Initial format direction

The first format version will be a versioned project package containing a document manifest and embedded assets. The manifest records:

- Format version and project metadata.
- Unit system.
- Drawing objects and geometry.
- Layers and visibility.
- Discipline-specific object properties.
- Symbol and asset references.

## Compatibility rules

- Validate the format version before loading.
- Reject malformed, non-finite, or unsupported geometry.
- Preserve unknown optional metadata where practical.
- Do not silently discard data during save or migration.
- Add migration tests whenever the format changes.

This describes the intended contract. Serialization and package handling will be implemented with the storage milestone.
