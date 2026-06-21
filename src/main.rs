slint::include_modules!();

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use slint::{ModelRc, VecModel};
use std::{env, ffi::OsString, fs, path::PathBuf};

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let document = load_document();

    app.set_document_title(document.title.into());
    app.set_document_blocks(ModelRc::new(VecModel::from(document.blocks)));

    app.run()
}

struct Document {
    title: String,
    blocks: Vec<MarkdownBlock>,
}

fn load_document() -> Document {
    let mut args = env::args_os();
    let _program = args.next();

    match args.next() {
        Some(path) => read_document(PathBuf::from(path)),
        None => Document {
            title: "Markdown Viewer".to_string(),
            blocks: vec![paragraph_block("Usage: markdown-viewer <file.md>")],
        },
    }
}

fn read_document(path: PathBuf) -> Document {
    let title = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Markdown Viewer")
        .to_string();

    match fs::read_to_string(&path) {
        Ok(text) => Document {
            title,
            blocks: parse_markdown_blocks(&text),
        },
        Err(error) => {
            let path = display_path(path.into_os_string());
            let text = format!("Failed to read Markdown file:\n{path}\n\n{error}");
            eprintln!("{text}");
            Document {
                title,
                blocks: vec![paragraph_block(text)],
            }
        }
    }
}

fn display_path(path: OsString) -> String {
    path.into_string()
        .unwrap_or_else(|path| path.to_string_lossy().into_owned())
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

fn parse_markdown_blocks(markdown: &str) -> Vec<MarkdownBlock> {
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

fn push_block(blocks: &mut Vec<MarkdownBlock>, block: PendingBlock) {
    let text = block.text.trim().to_string();

    if text.is_empty() {
        return;
    }

    match block.kind {
        BlockKind::Heading(level) => blocks.push(MarkdownBlock {
            kind: "heading".into(),
            level: level.into(),
            text: text.into(),
        }),
        BlockKind::Paragraph => blocks.push(MarkdownBlock {
            kind: "paragraph".into(),
            level: 0,
            text: text.into(),
        }),
        BlockKind::CodeBlock => blocks.push(MarkdownBlock {
            kind: "code".into(),
            level: 0,
            text: text.into(),
        }),
    }
}

fn paragraph_block(text: impl Into<String>) -> MarkdownBlock {
    MarkdownBlock {
        kind: "paragraph".into(),
        level: 0,
        text: text.into().into(),
    }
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
        assert_eq!(blocks[0].kind.as_str(), "heading");
        assert_eq!(blocks[0].level, 1);
        assert_eq!(blocks[0].text.as_str(), "Title");
        assert_eq!(blocks[1].kind.as_str(), "paragraph");
        assert_eq!(blocks[1].text.as_str(), "Hello Markdown.");
        assert_eq!(blocks[2].kind.as_str(), "code");
        assert_eq!(blocks[2].text.as_str(), "fn main() {}");
    }

    #[test]
    fn keeps_soft_breaks_inside_paragraphs() {
        let blocks = parse_markdown_blocks("first\nsecond\n");

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].text.as_str(), "first\nsecond");
    }
}
