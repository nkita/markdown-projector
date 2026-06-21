# Agent Notes

## Project Goal

This project aims to build a Markdown viewer-only application that is lightweight, extremely fast, and highly efficient in CPU and memory usage.

The app should focus on one job: displaying rendered Markdown quickly and reliably. It is not an editor. Editing, document management, sync, publishing, collaboration, and other broad productivity features are outside the core goal unless explicitly requested.

## Development Principles

- Keep the application small and focused.
- Prefer simple, direct implementations over broad abstractions.
- Optimize for startup time, rendering latency, CPU usage, and memory footprint.
- Avoid background work unless it is necessary for preview rendering.
- Avoid heavy dependencies unless they clearly improve performance, correctness, or maintainability.
- Keep UI minimal and functional. The rendered Markdown view should be the main experience.
- Do not add features that make the app slower, larger, or more complex without a clear reason.

## Performance Priorities

1. Fast startup.
2. Low memory usage.
3. Low CPU usage while idle.
4. Fast Markdown parsing and rendering.
5. Smooth updates when the source Markdown changes.

## Implementation Guidance

- Measure before making performance claims.
- Prefer incremental updates when they are simpler or clearly faster.
- Cache only when it reduces real repeated work and does not significantly increase memory use.
- Keep rendering paths predictable and easy to profile.
- Treat idle CPU usage as a bug when it is avoidable.
- Keep build artifacts such as `target/` out of version control.

## Rendering Architecture Direction

Use a native rendering path instead of WebView-first rendering.

The preferred architecture is:

```text
Markdown file bytes
  -> UTF-8 text
  -> Markdown event stream
  -> lightweight render block model
  -> layout cache
  -> visible block range
  -> native UI rendering
```

- Prefer `pulldown-cmark` for Markdown parsing because a pull/event parser fits a lightweight viewer-only pipeline.
- Prefer a compact render block model over storing HTML or a full document editor model.
- Render only the visible range when documents become large.
- Keep layout data cacheable per block: height, style, text ranges, and optional measured text metrics.
- Start with full reparse on file changes. Add incremental parsing only if measurement shows it is necessary.
- Avoid idle redraw loops. The viewer should redraw on input, file load, file change, resize, scroll, or explicit state changes.

## UI Framework Direction

Slint is the current preferred UI framework.

- Slint is a good fit for a small native viewer because it is lightweight, declarative, and not WebView-based.
- Keep using Slint unless measurement or implementation constraints show it cannot meet preview rendering requirements.
- Use Slint for windowing, basic layout, scrolling, and view components.
- Keep Markdown parsing and render block generation in Rust, then pass display-ready data into Slint.

Other framework positions:

- `egui`: good fallback for fast prototyping or custom painted rendering, but its immediate-mode model needs careful redraw control for low idle CPU.
- `iced`: reasonable for structured application state, but likely heavier than needed for a viewer-only app.
- `Tauri` or other WebView-based stacks: avoid as the primary direction because HTML/CSS/WebView adds a heavier rendering layer than this project needs.
- `Dioxus`: avoid for the core app because its web/fullstack orientation is broader than the viewer-only goal.

## Markdown Feature Direction

- Target CommonMark first.
- Add GitHub Flavored Markdown features only when useful for viewing real documents, such as tables, task lists, and strikethrough.
- Keep code blocks plain at first. Add syntax highlighting only after evaluating binary size, memory use, startup cost, and rendering cost.
- Treat image support as optional and lazy-loaded so text preview remains fast.
- Links may be rendered, but navigation and browser integration should stay minimal.

## Non-Goals

- Any Markdown editing features.
- Rich document management.
- Cloud sync or collaboration.
- Plugin systems.
- Large theming frameworks.
- Feature-heavy UI controls unrelated to previewing Markdown.

## Default Decision Rule

When choosing between features or implementations, prefer the option that keeps the app faster, smaller, and easier to reason about while still providing a correct Markdown preview.
