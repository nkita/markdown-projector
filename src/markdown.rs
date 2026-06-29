use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

#[derive(Clone, Debug, PartialEq)]
pub enum RenderBlock {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    CodeBlock { text: String },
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

pub fn parse_markdown_blocks(markdown: &str) -> Vec<RenderBlock> {
    let parser = Parser::new(markdown);
    let mut block_parser = BlockParser::new();

    for event in parser {
        block_parser.push_event(event);
    }

    let mut blocks = block_parser.finish();

    if blocks.is_empty() && !markdown.is_empty() {
        blocks.push(paragraph_block(markdown));
    }

    blocks
}

struct BlockParser {
    blocks: Vec<RenderBlock>,
    pending: Option<PendingBlock>,
}

impl BlockParser {
    fn new() -> Self {
        Self {
            blocks: Vec::new(),
            pending: None,
        }
    }

    fn push_event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                self.start_block(BlockKind::Heading(heading_level(level)));
            }
            Event::Start(Tag::Paragraph) => {
                self.start_block(BlockKind::Paragraph);
            }
            Event::Start(Tag::CodeBlock(_)) => {
                self.start_block(BlockKind::CodeBlock);
            }
            Event::End(TagEnd::Heading(_))
            | Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::CodeBlock) => {
                self.finish_block();
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(block) = self.pending.as_mut() {
                    block.text.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(block) = self.pending.as_mut() {
                    block.text.push('\n');
                }
            }
            _ => {}
        }
    }

    fn start_block(&mut self, kind: BlockKind) {
        if self.pending.is_some() {
            self.finish_block();
        }

        self.pending = Some(PendingBlock {
            kind,
            text: String::new(),
        });
    }

    fn finish_block(&mut self) {
        if let Some(block) = self.pending.take() {
            push_block(&mut self.blocks, block);
        }
    }

    fn finish(mut self) -> Vec<RenderBlock> {
        self.finish_block();
        self.blocks
    }
}

fn push_block(blocks: &mut Vec<RenderBlock>, block: PendingBlock) {
    match block.kind {
        BlockKind::Heading(level) => {
            let text = block.text.trim().to_string();
            if !text.is_empty() {
                blocks.push(RenderBlock::Heading { level, text });
            }
        }
        BlockKind::Paragraph => {
            let text = block.text.trim().to_string();
            if !text.is_empty() {
                blocks.push(RenderBlock::Paragraph { text });
            }
        }
        BlockKind::CodeBlock => blocks.push(RenderBlock::CodeBlock {
            text: trim_code_block_end(block.text),
        }),
    }
}

fn trim_code_block_end(mut text: String) -> String {
    while text.ends_with('\n') {
        text.pop();
    }

    text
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
    fn preserves_code_block_indentation() {
        let blocks = parse_markdown_blocks("```text\n  indented\n\n```\n");

        assert_eq!(
            blocks,
            vec![RenderBlock::CodeBlock {
                text: "  indented".to_string()
            }]
        );
    }

    #[test]
    fn keeps_empty_code_blocks_visible() {
        let blocks = parse_markdown_blocks("```\n```\n");

        assert_eq!(
            blocks,
            vec![RenderBlock::CodeBlock {
                text: String::new()
            }]
        );
    }
}
