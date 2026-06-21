# Development Plan

This project should be developed in small, measurable steps. The goal is to keep the application focused as a Markdown viewer-only app while preserving startup speed, low CPU usage, and low memory usage.

## Step 1: Open a Markdown File

Accept one Markdown file path from the command line.

Example:

```sh
cargo run -- sample.md
```

The app should:

- Read the file as UTF-8 text.
- Show a clear error when the file cannot be read.
- Avoid editor behavior.
- Avoid adding file management features.

## Step 2: Plain Text Viewer

Display the loaded Markdown source as plain text in a scrollable view.

The purpose of this step is to establish the viewer-only application shell:

- Window opens quickly.
- File content is visible.
- Content can be scrolled.
- Text cannot be edited.
- Idle CPU usage stays low.

## Step 3: Add Markdown Parsing

Add `pulldown-cmark` and parse Markdown as an event stream.

Start with only the most important block types:

- Heading
- Paragraph
- Code block

Do not add syntax highlighting, tables, images, or rich navigation yet.

## Step 4: Introduce a Render Block Model

Convert Markdown parser events into a compact render model.

Initial shape:

```rust
enum RenderBlock {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    CodeBlock { text: String },
}
```

This model should represent display-ready structure, not an editor document model.

## Step 5: Render Blocks in Slint

Pass the render block model from Rust to Slint and display each block with minimal styling.

Initial styling goals:

- Headings are visually distinct.
- Paragraphs are readable.
- Code blocks are visually separated.
- The rendered Markdown view remains the main UI.

## Step 6: Handle Larger Files

Only optimize for large files after the basic viewer works.

Potential improvements:

- Cache layout data per block.
- Render only visible blocks.
- Avoid repeated parsing when the file has not changed.
- Measure before adding complex incremental parsing.

## Step 7: Add Minimal Markdown Features

Add features only when they are useful for viewing real documents.

Likely order:

1. Lists
2. Block quotes
3. Horizontal rules
4. Links
5. Tables
6. Task lists
7. Strikethrough

Keep each feature small and independently testable.

## Step 8: Measure Performance

Track performance before making optimization claims.

Measure:

- Startup time
- Memory usage
- Idle CPU usage
- Parse time for 1 MB, 5 MB, and 10 MB Markdown files
- Render time for large files
- Scroll responsiveness

## Current Next Step

Implement Step 1 and Step 2 first:

```sh
cargo run -- sample.md
```

The app should open the file and show the Markdown source as non-editable, scrollable plain text.
