//! Delegated to `hyprlume-shell` (GPUI Shortcuts & Settings overlay).
//!
//! `hyprlume-comp` does not render a built-in Cairo/Pango hotkey overlay.

use std::cell::RefCell;
use std::rc::Rc;

use niri_config::{Config, ModKey};
use smithay::output::Output;

use crate::render_helpers::primary_gpu_texture::PrimaryGpuTextureRenderElement;
use crate::render_helpers::renderer::NiriRenderer;

pub struct HotkeyOverlay;

impl HotkeyOverlay {
    pub fn new(_config: Rc<RefCell<Config>>, _mod_key: ModKey) -> Self {
        Self
    }

    pub fn show(&mut self) -> bool {
        false
    }

    pub fn hide(&mut self) -> bool {
        false
    }

    pub fn is_open(&self) -> bool {
        false
    }

    pub fn on_hotkey_config_updated(&mut self, _mod_key: ModKey) {}

    pub fn render<R: NiriRenderer>(
        &self,
        _renderer: &mut R,
        _output: &Output,
    ) -> Option<PrimaryGpuTextureRenderElement> {
        None
    }

    pub fn a11y_text(&self) -> String {
        String::new()
    }
}
