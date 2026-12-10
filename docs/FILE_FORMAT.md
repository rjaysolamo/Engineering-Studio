# Native Project File Format

## Extension

The native project extension is `.estudio`.

## Version 1

Version 1 is a UTF-8 JSON document envelope with two top-level fields:

- `format_version`: the integer format version, currently `1`.
- `document`: the serialized Engineering Studio document, including project metadata, unit system, discipline, layers, and drawing entities with geometry.

The storage API provides validated `encode_document` and `decode_document` functions, plus filesystem `save_document` and `load_document` functions.

## Validation and compatibility

- Loading rejects missing or unsupported format versions.
- Loading validates document IDs and names, unique layer and entity IDs, entity layer references, and all geometry dimensions and coordinates.
- Saving validates the document before writing.
- Files are written to a temporary sibling file and then renamed into place to avoid truncating an existing project when writing fails.
- Future format changes must increment the format version and include migration or compatibility tests.
- Unknown optional metadata is not currently preserved; version 1 rejects document fields that cannot be deserialized into the current model.

## Scope

Version 1 stores document data only. Embedded assets, external references, discipline-specific extensions, and migration tooling are future format work.
