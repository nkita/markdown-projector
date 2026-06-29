use crate::{MarkdownBlock, layout::VisibleBlock, markdown::RenderBlock};

const KIND_HEADING: i32 = 1;
const KIND_PARAGRAPH: i32 = 2;
const KIND_CODE: i32 = 3;

pub fn markdown_blocks(blocks: Vec<VisibleBlock<'_>>) -> Vec<MarkdownBlock> {
    blocks.into_iter().map(markdown_block).collect()
}

fn markdown_block(block: VisibleBlock<'_>) -> MarkdownBlock {
    match block.block {
        RenderBlock::Heading { level, text } => MarkdownBlock {
            kind: KIND_HEADING,
            level: (*level).into(),
            text: text.clone().into(),
            top: block.top,
            height: block.height,
        },
        RenderBlock::Paragraph { text } => MarkdownBlock {
            kind: KIND_PARAGRAPH,
            level: 0,
            text: text.clone().into(),
            top: block.top,
            height: block.height,
        },
        RenderBlock::CodeBlock { text } => MarkdownBlock {
            kind: KIND_CODE,
            level: 0,
            text: text.clone().into(),
            top: block.top,
            height: block.height,
        },
    }
}
