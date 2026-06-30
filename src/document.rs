use crate::{
    layout::{
        LayoutBlock, OVERSCAN_PX, VisibleBlock, block_bottom, cumulative_layout, layout_blocks,
        relayout_blocks,
    },
    markdown::parse_markdown_blocks,
};
use std::{env, ffi::OsString, fs, path::PathBuf};

pub struct Document {
    title: String,
    blocks: Vec<LayoutBlock>,
    cumulative_tops: Vec<f32>,
    total_height: f32,
    layout_width_px: f32,
    visible_start_y: f32,
    visible_end_y: f32,
}

const DEFAULT_LAYOUT_WIDTH_PX: f32 = 640.0;

pub fn load_document() -> Document {
    let mut args = env::args_os();
    let _program = args.next();

    match args.next() {
        Some(path) => Document::open(PathBuf::from(path)),
        None => Document::new(
            "Markdown Viewer".to_string(),
            "Usage: markdown-viewer <file.md>",
        ),
    }
}

impl Document {
    pub fn new(title: String, markdown: impl AsRef<str>) -> Self {
        let blocks = layout_blocks(
            parse_markdown_blocks(markdown.as_ref()),
            DEFAULT_LAYOUT_WIDTH_PX,
        );
        let (cumulative_tops, total_height) = cumulative_layout(&blocks);

        Self {
            title,
            blocks,
            cumulative_tops,
            total_height,
            layout_width_px: DEFAULT_LAYOUT_WIDTH_PX,
            visible_start_y: 0.0,
            visible_end_y: 0.0,
        }
    }

    pub fn open(path: PathBuf) -> Self {
        let title = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Markdown Viewer")
            .to_string();

        match fs::read_to_string(&path) {
            Ok(text) => Self::new(title, text),
            Err(error) => {
                let path = display_path(path.into_os_string());
                let text = format!("Failed to read Markdown file:\n{path}\n\n{error}");
                eprintln!("{text}");
                Self::new(title, text)
            }
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn total_height(&self) -> f32 {
        self.total_height.max(1.0)
    }

    pub fn relayout_for_width(&mut self, width_px: f32) -> bool {
        let width_px = width_px.max(1.0);
        if (self.layout_width_px - width_px).abs() < 1.0 {
            return false;
        }

        relayout_blocks(&mut self.blocks, width_px);
        let (cumulative_tops, total_height) = cumulative_layout(&self.blocks);
        self.cumulative_tops = cumulative_tops;
        self.total_height = total_height;
        self.layout_width_px = width_px;
        self.visible_start_y = 0.0;
        self.visible_end_y = 0.0;
        true
    }

    pub fn visible_range_contains(&self, viewport_top: f32, viewport_bottom: f32) -> bool {
        viewport_top >= self.visible_start_y && viewport_bottom <= self.visible_end_y
    }

    pub fn visible_blocks(
        &mut self,
        viewport_top: f32,
        viewport_height: f32,
    ) -> Vec<VisibleBlock<'_>> {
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
            .map(|(offset, block)| VisibleBlock {
                block: &block.block,
                top: self.cumulative_tops[start_index + offset],
                height: block.estimated_height,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_visible_blocks_from_pixel_range() {
        let mut document = Document::new(
            "test.md".to_string(),
            "# Title\n\nfirst paragraph\n\nsecond paragraph\n\nthird paragraph",
        );
        let visible = document.visible_blocks(0.0, 100.0);

        assert!(!visible.is_empty());
        assert!(matches!(
            visible[0].block,
            crate::markdown::RenderBlock::Heading { .. }
        ));
        assert!(visible.iter().all(|block| block.top >= 0.0));
        drop(visible);

        assert!(document.visible_range_contains(0.0, 100.0));
    }

    #[test]
    fn relayouts_for_changed_view_width() {
        let mut document = Document::new("test.md".to_string(), &"x".repeat(200));
        let initial_height = document.total_height();

        assert!(document.relayout_for_width(120.0));
        assert!(document.total_height() > initial_height);
        assert!(!document.visible_range_contains(0.0, 100.0));
    }
}
