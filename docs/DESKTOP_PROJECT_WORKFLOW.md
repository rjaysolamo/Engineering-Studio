# Desktop Project Workflow

The desktop workspace uses the native `.estudio` project format from `studio-storage`.

## File actions

- **New** replaces the active document with a blank Architecture project.
- **Open** selects an `.estudio` file, loads it, and validates it before replacing the active document.
- **Save** writes to the active project path. If the project has not been saved yet, it opens the save dialog.
- **Save As** always asks for a destination and writes the `.estudio` extension.

The title area shows the active document name and saved path. The status bar reports successful file operations. Errors are displayed in the workspace without discarding the current document.

## Data flow

The workspace renders geometry from the active `Document` model. Saving delegates to `studio_storage::save_document`; opening delegates to `studio_storage::load_document`. The storage layer owns format versioning, validation, and safe file replacement.

File dialogs are provided by the Rust `rfd` crate. This integration is desktop-only; the WebAssembly app does not depend on native file dialogs.
