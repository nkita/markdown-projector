slint::include_modules!();

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use slint::{ModelRc, VecModel};
use std::{cell::RefCell, env, ffi::OsString, fs, path::PathBuf, rc::Rc};

const INITIAL_VIEWPORT_HEIGHT_PX: f32 = 520.0;
const OVERSCAN_PX: f32 = 1_200.0;
const ESTIMATED_TEXT_WIDTH_CHARS: usize = 86;

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let document = Rc::new(RefCell::new(load_document()));

    {
        let mut document = document.borrow_mut();
        app.set_document_title(document.title.clone().into());
        app.set_total_height(document.total_height());
        set_visible_document_blocks(&app, &mut document, 0.0, INITIAL_VIEWPORT_HEIGHT_PX);
    }

    let app_weak = app.as_weak();
    app.on_visible_range_changed(move |scroll_y, viewport_height| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };

        let viewport_top = (-scroll_y).max(0.0);
        let viewport_bottom = viewport_top + viewport_height.max(0.0);
        let mut document = document.borrow_mut();

        if document.visible_range_contains(viewport_top, viewport_bottom) {
            return;
        }

        set_visible_document_blocks(&app, &mut document, viewport_top, viewport_height);
    });

    app.run()
}

struct Document {
    title: String,
    blocks: Vec<LayoutBlock>,
    cumulative_tops: Vec<f32>,
    total_height: f32,
    visible_start_y: f32,
    visible_end_y: f32,
}

fn load_document() -> Document {
    let mut args = env::args_os();
    let _program = args.next();

    match args.next() {
        Some(path) => read_document(PathBuf::from(path)),
        None => Document::new(
            "Markdown Viewer".to_string(),
            "Usage: markdown-viewer <file.md>",
        ),
    }
}

fn read_document(path: PathBuf) -> Document {
    let title = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Markdown Viewer")
        .to_string();

    match fs::read_to_string(&path) {
        Ok(text) => Document::new(title, text),
        Err(error) => {
            let path = display_path(path.into_os_string());
            let text = format!("Failed to read Markdown file:\n{path}\n\n{error}");
            eprintln!("{text}");
            Document::new(title, text)
        }
    }
}

impl Document {
    fn new(title: String, markdown: impl AsRef<str>) -> Self {
        let blocks = layout_blocks(parse_markdown_blocks(markdown.as_ref()));
        let (cumulative_tops, total_height) = cumulative_layout(&blocks);

        Self {
            title,
            blocks,
            cumulative_tops,
            total_height,
            visible_start_y: 0.0,
            visible_end_y: 0.0,
        }
    }

    fn total_height(&self) -> f32 {
        self.total_height.max(1.0)
    }

    fn visible_range_contains(&self, viewport_top: f32, viewport_bottom: f32) -> bool {
        viewport_top >= self.visible_start_y && viewport_bottom <= self.visible_end_y
    }

    fn visible_blocks(&mut self, viewport_top: f32, viewport_height: f32) -> Vec<MarkdownBlock> {
        if self.blocks.is_empty() {
            return Vec::new();
        }

        let visible_start = (viewport_top - OVERSCAN_PX).max(0.0);
        let visible_end = (viewport_top + viewport_height + OVERSCAN_PX).min(self.total_height());
        let start_index = self.block_at_y(visible_start);
        let end_index = self.block_after_y(visible_end);

        self.visible_start_y = self.cumulative_tops[start_index];
        self.visible_end_y = block_bottom(&self.blocks, &self.cumulative_tops, end_index - 1);

        self.blocks[start_index..end_index]
            .iter()
            .enumerate()
            .map(|(offset, block)| {
                block.to_markdown_block(self.cumulative_tops[start_index + offset])
            })
            .collect()
    }

    fn block_at_y(&self, y: f32) -> usize {
        match self
            .cumulative_tops
            .binary_search_by(|top| top.total_cmp(&y))
        {
            Ok(index) => index,
            Err(index) => index.saturating_sub(1),
        }
    }

    fn block_after_y(&self, y: f32) -> usize {
        let index = match self
            .cumulative_tops
            .binary_search_by(|top| top.total_cmp(&y))
        {
            Ok(index) => index + 1,
            Err(index) => index,
        };

        index.clamp(1, self.blocks.len())
    }
}

fn display_path(path: OsString) -> String {
    path.into_string()
        .unwrap_or_else(|path| path.to_string_lossy().into_owned())
}

fn layout_blocks(blocks: Vec<RenderBlock>) -> Vec<LayoutBlock> {
    blocks
        .into_iter()
        .map(|block| {
            let estimated_height = estimate_block_height(&block);
            LayoutBlock {
                block,
                estimated_height,
            }
        })
        .collect()
}

fn cumulative_layout(blocks: &[LayoutBlock]) -> (Vec<f32>, f32) {
    let mut tops = Vec::with_capacity(blocks.len());
    let mut y = 0.0;

    for block in blocks {
        tops.push(y);
        y += block.estimated_height;
    }

    (tops, y)
}

fn estimate_block_height(block: &RenderBlock) -> f32 {
    match block {
        RenderBlock::Heading { level, text } => {
            let line_height = if *level <= 1 {
                36.0
            } else if *level == 2 {
                30.0
            } else {
                26.0
            };

            wrapped_line_count(text, ESTIMATED_TEXT_WIDTH_CHARS) as f32 * line_height + 16.0
        }
        RenderBlock::Paragraph { text } => {
            wrapped_line_count(text, ESTIMATED_TEXT_WIDTH_CHARS) as f32 * 22.0 + 14.0
        }
        RenderBlock::CodeBlock { text } => text.lines().count().max(1) as f32 * 20.0 + 28.0,
    }
}

fn wrapped_line_count(text: &str, chars_per_line: usize) -> usize {
    let chars_per_line = chars_per_line.max(1);
    text.split('\n')
        .map(|line| {
            let char_count = line.chars().count();
            char_count.div_ceil(chars_per_line).max(1)
        })
        .sum()
}

fn block_bottom(blocks: &[LayoutBlock], cumulative_tops: &[f32], index: usize) -> f32 {
    cumulative_tops[index] + blocks[index].estimated_height
}

fn set_visible_document_blocks(
    app: &AppWindow,
    document: &mut Document,
    viewport_top: f32,
    viewport_height: f32,
) {
    app.set_document_blocks(ModelRc::new(VecModel::from(
        document.visible_blocks(viewport_top, viewport_height),
    )));
}

#[derive(Clone, Copy)]
enum BlockKind {
    Heading(u8),
    Paragraph,
    CodeBlock,
}

struct PendingBlock {
    kind: BlockKind,
    text: String,
}

struct LayoutBlock {
    block: RenderBlock,
    estimated_height: f32,
}

impl LayoutBlock {
    fn to_markdown_block(&self, top: f32) -> MarkdownBlock {
        match &self.block {
            RenderBlock::Heading { level, text } => MarkdownBlock {
                kind: "heading".into(),
                level: (*level).into(),
                text: text.clone().into(),
                top,
                height: self.estimated_height,
            },
            RenderBlock::Paragraph { text } => MarkdownBlock {
                kind: "paragraph".into(),
                level: 0,
                text: text.clone().into(),
                top,
                height: self.estimated_height,
            },
            RenderBlock::CodeBlock { text } => MarkdownBlock {
                kind: "code".into(),
                level: 0,
                text: text.clone().into(),
                top,
                height: self.estimated_height,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum RenderBlock {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    CodeBlock { text: String },
}

fn parse_markdown_blocks(markdown: &str) -> Vec<RenderBlock> {
    let parser = Parser::new(markdown);
    let mut blocks = Vec::new();
    let mut pending: Option<PendingBlock> = None;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                pending = Some(PendingBlock {
                    kind: BlockKind::Heading(heading_level(level)),
                    text: String::new(),
                });
            }
            Event::Start(Tag::Paragraph) => {
                pending = Some(PendingBlock {
                    kind: BlockKind::Paragraph,
                    text: String::new(),
                });
            }
            Event::Start(Tag::CodeBlock(_)) => {
                pending = Some(PendingBlock {
                    kind: BlockKind::CodeBlock,
                    text: String::new(),
                });
            }
            Event::End(TagEnd::Heading(_))
            | Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::CodeBlock) => {
                if let Some(block) = pending.take() {
                    push_block(&mut blocks, block);
                }
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(block) = pending.as_mut() {
                    block.text.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(block) = pending.as_mut() {
                    block.text.push('\n');
                }
            }
            _ => {}
        }
    }

    if blocks.is_empty() && !markdown.is_empty() {
        blocks.push(paragraph_block(markdown));
    }

    blocks
}

fn push_block(blocks: &mut Vec<RenderBlock>, block: PendingBlock) {
    let text = block.text.trim().to_string();

    if text.is_empty() {
        return;
    }

    match block.kind {
        BlockKind::Heading(level) => blocks.push(RenderBlock::Heading { level, text }),
        BlockKind::Paragraph => blocks.push(RenderBlock::Paragraph { text }),
        BlockKind::CodeBlock => blocks.push(RenderBlock::CodeBlock { text }),
    }
}

fn paragraph_block(text: impl Into<String>) -> RenderBlock {
    RenderBlock::Paragraph { text: text.into() }
}

fn heading_level(level: HeadingLevel) -> u8 {
    level as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_paragraphs_and_code_blocks() {
        let blocks =
            parse_markdown_blocks("# Title\n\nHello **Markdown**.\n\n```rust\nfn main() {}\n```\n");

        assert_eq!(blocks.len(), 3);
        assert_eq!(
            blocks[0],
            RenderBlock::Heading {
                level: 1,
                text: "Title".to_string()
            }
        );
        assert_eq!(
            blocks[1],
            RenderBlock::Paragraph {
                text: "Hello Markdown.".to_string()
            }
        );
        assert_eq!(
            blocks[2],
            RenderBlock::CodeBlock {
                text: "fn main() {}".to_string()
            }
        );
    }

    #[test]
    fn keeps_soft_breaks_inside_paragraphs() {
        let blocks = parse_markdown_blocks("first\nsecond\n");

        assert_eq!(blocks.len(), 1);
        assert_eq!(
            blocks[0],
            RenderBlock::Paragraph {
                text: "first\nsecond".to_string()
            }
        );
    }

    #[test]
    fn estimates_wrapped_block_height() {
        let short = RenderBlock::Paragraph {
            text: "short paragraph".to_string(),
        };
        let long = RenderBlock::Paragraph {
            text: "x".repeat(ESTIMATED_TEXT_WIDTH_CHARS + 1),
        };

        assert!(estimate_block_height(&long) > estimate_block_height(&short));
    }

    #[test]
    fn builds_cumulative_block_layout() {
        let blocks = layout_blocks(vec![
            RenderBlock::Heading {
                level: 1,
                text: "Title".to_string(),
            },
            RenderBlock::Paragraph {
                text: "Body".to_string(),
            },
        ]);
        let (tops, total_height) = cumulative_layout(&blocks);

        assert_eq!(tops, vec![0.0, blocks[0].estimated_height]);
        assert_eq!(
            total_height,
            blocks[0].estimated_height + blocks[1].estimated_height
        );
    }

    #[test]
    fn selects_visible_blocks_from_pixel_range() {
        let mut document = Document::new(
            "test.md".to_string(),
            "# Title\n\nfirst paragraph\n\nsecond paragraph\n\nthird paragraph",
        );
        let visible = document.visible_blocks(0.0, 100.0);

        assert!(!visible.is_empty());
        assert_eq!(visible[0].kind.as_str(), "heading");
        assert!(document.visible_range_contains(0.0, 100.0));
        assert!(visible.iter().all(|block| block.top >= 0.0));
    }
}
