# Architecture and Design

## Purpose

This project is a lightweight Markdown viewer. It is intentionally viewer-only:
it loads Markdown, converts it into a compact display model, and renders the
visible portion in a native Slint UI.

Editing, document management, synchronization, publishing, collaboration, and
plugin systems are outside the core design unless explicitly requested.

## Design Goals

- Fast startup.
- Low memory usage.
- Low idle CPU usage.
- Predictable rendering behavior.
- Small, testable Rust modules.
- Native UI rendering instead of WebView-first rendering.
- A compact Markdown render model instead of an editor document model.

When a design choice trades features against size, speed, or simplicity, prefer
the option that keeps the viewer faster, smaller, and easier to reason about.

## Runtime Data Flow

```text
CLI argument or file dialog path
  -> UTF-8 Markdown text
  -> pulldown-cmark event stream
  -> RenderBlock list
  -> LayoutBlock list with estimated heights
  -> Document state with cumulative block positions
  -> visible block range plus overscan
  -> Slint MarkdownBlock model
  -> AppWindow rendering
```

The key boundary is between Rust and Slint:

- Rust owns Markdown parsing, layout estimation, document state, and visible
  range selection.
- Slint owns window layout, scrolling, simple visual styling, and event
  callbacks.

## Module Responsibilities

### `src/main.rs`

Application wiring.

- Creates `AppWindow`.
- Loads the initial `Document`.
- Stores document state in `Rc<RefCell<Document>>` for UI callbacks.
- Handles scroll and viewport-size callbacks.
- Handles file-open requests from the Slint UI.
- Pushes only the currently visible Markdown blocks into Slint.

This file should stay thin. Parsing, layout, and UI conversion belong in the
dedicated modules below.

### `src/document.rs`

Document-level state and viewport selection.

- Loads Markdown from the CLI argument or file dialog path.
- Builds layout-ready blocks from Markdown text.
- Stores cumulative block top positions and total document height.
- Recomputes estimated block heights when the viewport width changes.
- Tracks the currently materialized visible range.
- Uses binary search over cumulative positions to select visible blocks.

`Document` is not an editor model. It should represent enough state to render a
loaded Markdown document efficiently.

### `src/markdown.rs`

Markdown parsing.

- Uses `pulldown-cmark` as an event parser.
- Converts parser events into compact `RenderBlock` values.
- Currently supports headings, paragraphs, and code blocks.
- Preserves code block indentation and soft breaks where relevant.

This module should remain focused on Markdown structure. It should not know
about Slint types or viewport layout.

### `src/layout.rs`

Layout estimation and visible block metadata.

- Wraps `RenderBlock` values in `LayoutBlock`.
- Estimates block heights from simple text-width and wrapping heuristics.
- Builds cumulative top positions.
- Re-estimates existing blocks for a new viewport width without reparsing
  Markdown.
- Defines overscan through `OVERSCAN_PX`.
- Provides `VisibleBlock` references for the selected viewport range.

The current layout is estimated, not measured by the UI engine. Any change that
depends on precise text metrics should account for possible drift between Rust
estimates and Slint-rendered text. Height estimates should stay conservative
enough to avoid block overlap when Slint's actual text layout is taller than the
Rust-side estimate.

### `src/ui_model.rs`

Rust-to-Slint model conversion.

- Converts `VisibleBlock` values into generated Slint `MarkdownBlock` structs.
- Maps Rust enum variants to integer kind constants used by `app-window.slint`.
- Keeps Slint-specific data shaping out of parsing and layout modules.

### `ui/app-window.slint`

Native UI definition.

- Defines `MarkdownBlock` for the generated Rust bindings.
- Defines `AppWindow` properties and callbacks.
- Provides the native menu bar, scroll view, and block rendering.
- Positions blocks by their Rust-calculated `top` and `height` values.
- Uses read-only selectable text inputs for rendered block text so users can
  select and copy Markdown content without enabling editing.
- Uses an app-defined wide vertical scrollbar for better pointer usability on
  desktop Windows.

The UI should stay minimal and keep the rendered Markdown view as the primary
experience.

## Rendering and Virtualization

The app does not pass the entire document to Slint on every scroll event.
Instead:

1. Slint reports `viewport-y`, visible height, and visible width through
   `visible-range-changed`.
2. Rust converts the negative scroll coordinate into a positive document-space
   viewport top.
3. `Document` updates estimated block heights if the visible width changed.
4. `Document` checks whether the requested viewport is already covered by the
   cached visible range.
5. If not covered, `Document` selects blocks that intersect the viewport plus
   overscan.
6. Only those blocks are converted into `MarkdownBlock` values and assigned to
   `document-blocks`.

This keeps the UI model smaller for large documents and reduces repeated work
while scrolling inside the current overscanned range.

## State Ownership

The current UI runs on a single-threaded callback model.

- Shared document state is held as `Rc<RefCell<Document>>`.
- Each Slint callback receives its own `Rc` clone.
- The app weak handle is upgraded inside callbacks before UI updates.

Do not move the original `Rc` directly into one callback if another callback
also needs the same document state. Clone the `Rc` before each `move` closure.

## Error Handling

File loading errors are represented as a readable Markdown document containing
the failure message, and the error is also printed to stderr.

This keeps the viewer usable even when a file cannot be opened while avoiding a
larger error UI.

## Windows Desktop Packaging

Release builds on Windows use the GUI subsystem so the application starts like a
desktop app without opening a command prompt window.

GitHub Actions should publish both:

- A portable `markdown-viewer.exe`.
- A `markdown-viewer-setup.exe` installer generated with Inno Setup.

The installer is responsible for installing the executable under Program Files
and creating Start Menu and optional Desktop shortcuts. The portable executable
is still useful for quick testing and manual distribution.

## Performance Constraints

- Avoid idle redraw loops.
- Avoid reparsing Markdown during scroll.
- Avoid passing the full document model to Slint for every viewport change.
- Avoid adding heavy dependencies unless they clearly improve correctness,
  performance, or maintainability.
- Measure before making performance claims.

Current known limitation:

- Layout height is estimated from approximate character width. Long words, font
  differences, and non-Latin text can make Rust's layout estimate diverge from
  Slint's actual text layout.

## Testing Strategy

Current tests focus on module behavior:

- Markdown parsing behavior in `src/markdown.rs`.
- Layout height and cumulative positioning in `src/layout.rs`.
- Visible range selection in `src/document.rs`.

When adding Markdown features, prefer focused parser tests first, then layout or
document tests if the feature affects height, visibility, or UI conversion.

## Extension Guidelines

Add Markdown capabilities in small, independently testable steps. Preferred
order:

1. Lists.
2. Block quotes.
3. Horizontal rules.
4. Links.
5. Tables.
6. Task lists.
7. Strikethrough.

Keep syntax highlighting, image loading, file watching, and precise text
measurement behind explicit design decisions. Each can increase startup cost,
memory usage, rendering complexity, or binary size.

## Documentation Policy

Architecture and design decisions belong in this `specs/` directory. When code
changes alter module responsibilities, data flow, rendering behavior, state
ownership, or performance assumptions, update the relevant spec in the same
change.
