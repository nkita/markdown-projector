#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

slint::include_modules!();

mod document;
mod layout;
mod markdown;
mod ui_model;

use document::{Document, load_document};
use slint::{ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};

const INITIAL_VIEWPORT_HEIGHT_PX: f32 = 520.0;
const INITIAL_VIEWPORT_WIDTH_PX: f32 = 640.0;

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let document = Rc::new(RefCell::new(load_document()));

    {
        let mut document = document.borrow_mut();
        app.set_document_title(document.title().into());
        app.set_total_height(document.total_height());
        set_visible_document_blocks(
            &app,
            &mut document,
            0.0,
            INITIAL_VIEWPORT_HEIGHT_PX,
            INITIAL_VIEWPORT_WIDTH_PX,
        );
    }

    let app_weak = app.as_weak();
    let document_state = Rc::clone(&document);
    app.on_visible_range_changed(move |scroll_y, viewport_height, viewport_width| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };

        let viewport_top = (-scroll_y).max(0.0);
        let viewport_bottom = viewport_top + viewport_height.max(0.0);
        let mut document = document_state.borrow_mut();
        let relayouted = document.relayout_for_width(viewport_width);

        if !relayouted && document.visible_range_contains(viewport_top, viewport_bottom) {
            return;
        }

        app.set_total_height(document.total_height());
        set_visible_document_blocks(
            &app,
            &mut document,
            viewport_top,
            viewport_height,
            viewport_width,
        );
    });

    let app_weak = app.as_weak();
    let document_state = Rc::clone(&document);
    app.on_open_file_requested(move || {
        let Some(app) = app_weak.upgrade() else {
            return;
        };

        let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown"])
            .add_filter("Text", &["txt"])
            .pick_file()
        else {
            return;
        };

        let mut document = document_state.borrow_mut();
        *document = Document::open(path);
        let viewport_height = app.get_current_viewport_height();
        let viewport_width = app.get_current_viewport_width();
        app.set_document_title(document.title().into());
        app.set_total_height(document.total_height());
        set_visible_document_blocks(&app, &mut document, 0.0, viewport_height, viewport_width);
    });

    app.run()
}

fn set_visible_document_blocks(
    app: &AppWindow,
    document: &mut document::Document,
    viewport_top: f32,
    viewport_height: f32,
    viewport_width: f32,
) {
    if document.relayout_for_width(viewport_width) {
        app.set_total_height(document.total_height());
    }

    let blocks = ui_model::markdown_blocks(document.visible_blocks(viewport_top, viewport_height));
    app.set_document_blocks(ModelRc::new(VecModel::from(blocks)));
}
