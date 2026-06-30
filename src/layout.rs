use crate::markdown::RenderBlock;

pub const OVERSCAN_PX: f32 = 1_200.0;
const ESTIMATED_CHAR_WIDTH_PX: f32 = 7.5;
const MIN_ESTIMATED_TEXT_WIDTH_CHARS: usize = 12;

pub struct LayoutBlock {
    pub block: RenderBlock,
    pub estimated_height: f32,
}

pub struct VisibleBlock<'a> {
    pub block: &'a RenderBlock,
    pub top: f32,
    pub height: f32,
}

pub fn layout_blocks(blocks: Vec<RenderBlock>, text_width_px: f32) -> Vec<LayoutBlock> {
    let chars_per_line = estimated_chars_per_line(text_width_px);

    blocks
        .into_iter()
        .map(|block| {
            let estimated_height = estimate_block_height(&block, chars_per_line);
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

pub fn relayout_blocks(blocks: &mut [LayoutBlock], text_width_px: f32) {
    let chars_per_line = estimated_chars_per_line(text_width_px);

    for block in blocks {
        block.estimated_height = estimate_block_height(&block.block, chars_per_line);
    }
}

pub fn estimate_block_height(block: &RenderBlock, chars_per_line: usize) -> f32 {
    match block {
        RenderBlock::Heading { level, text } => {
            let line_height = if *level <= 1 {
                40.0
            } else if *level == 2 {
                34.0
            } else {
                30.0
            };

            wrapped_line_count(text, chars_per_line) as f32 * line_height + 28.0
        }
        RenderBlock::Paragraph { text } => {
            wrapped_line_count(text, chars_per_line) as f32 * 24.0 + 18.0
        }
        RenderBlock::CodeBlock { text } => text.lines().count().max(1) as f32 * 22.0 + 32.0,
    }
}

fn estimated_chars_per_line(text_width_px: f32) -> usize {
    (text_width_px / ESTIMATED_CHAR_WIDTH_PX)
        .floor()
        .max(MIN_ESTIMATED_TEXT_WIDTH_CHARS as f32) as usize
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
        let chars_per_line = 20;
        let long = RenderBlock::Paragraph {
            text: "x".repeat(chars_per_line + 1),
        };

        assert!(
            estimate_block_height(&long, chars_per_line)
                > estimate_block_height(&short, chars_per_line)
        );
    }

    #[test]
    fn builds_cumulative_block_layout() {
        let blocks = layout_blocks(
            vec![
                RenderBlock::Heading {
                    level: 1,
                    text: "Title".to_string(),
                },
                RenderBlock::Paragraph {
                    text: "Body".to_string(),
                },
            ],
            640.0,
        );
        let (tops, total_height) = cumulative_layout(&blocks);

        assert_eq!(tops, vec![0.0, blocks[0].estimated_height]);
        assert_eq!(
            total_height,
            blocks[0].estimated_height + blocks[1].estimated_height
        );
    }

    #[test]
    fn relayout_updates_wrapped_height_for_new_width() {
        let mut blocks = layout_blocks(
            vec![RenderBlock::Paragraph {
                text: "x".repeat(80),
            }],
            600.0,
        );
        let wide_height = blocks[0].estimated_height;

        relayout_blocks(&mut blocks, 120.0);

        assert!(blocks[0].estimated_height > wide_height);
    }
}
