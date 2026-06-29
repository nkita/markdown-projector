use crate::markdown::RenderBlock;

pub const OVERSCAN_PX: f32 = 1_200.0;
pub const ESTIMATED_TEXT_WIDTH_CHARS: usize = 86;

pub struct LayoutBlock {
    pub block: RenderBlock,
    pub estimated_height: f32,
}

pub struct VisibleBlock<'a> {
    pub block: &'a RenderBlock,
    pub top: f32,
    pub height: f32,
}

pub fn layout_blocks(blocks: Vec<RenderBlock>) -> Vec<LayoutBlock> {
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

pub fn cumulative_layout(blocks: &[LayoutBlock]) -> (Vec<f32>, f32) {
    let mut tops = Vec::with_capacity(blocks.len());
    let mut y = 0.0;

    for block in blocks {
        tops.push(y);
        y += block.estimated_height;
    }

    (tops, y)
}

pub fn estimate_block_height(block: &RenderBlock) -> f32 {
    match block {
        RenderBlock::Heading { level, text } => {
            let line_height = if *level <= 1 {
                40.0
            } else if *level == 2 {
                34.0
            } else {
                30.0
            };

            wrapped_line_count(text, ESTIMATED_TEXT_WIDTH_CHARS) as f32 * line_height + 28.0
        }
        RenderBlock::Paragraph { text } => {
            wrapped_line_count(text, ESTIMATED_TEXT_WIDTH_CHARS) as f32 * 24.0 + 18.0
        }
        RenderBlock::CodeBlock { text } => text.lines().count().max(1) as f32 * 22.0 + 32.0,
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

pub fn block_bottom(blocks: &[LayoutBlock], cumulative_tops: &[f32], index: usize) -> f32 {
    cumulative_tops[index] + blocks[index].estimated_height
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
