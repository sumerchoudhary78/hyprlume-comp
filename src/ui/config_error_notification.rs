//! Delegated to `hyprlume-shell` (GPUI Notifications).
//!
//! `hyprlume-comp` does not render built-in Cairo/Pango config banners; config
//! errors are logged and surfaced by `hyprlume-shell`.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use niri_config::Config;
use smithay::output::Output;

use crate::animation::Clock;
use crate::render_helpers::primary_gpu_texture::PrimaryGpuTextureRenderElement;
use crate::render_helpers::renderer::NiriRenderer;

pub struct ConfigErrorNotification;

impl ConfigErrorNotification {
    pub fn new(_clock: Clock, _config: Rc<RefCell<Config>>) -> Self {
        Self
    }

    pub fn show_created(&mut self, created_path: &Path) {
        info!(
            "Created default hyprlume-comp config at {}",
            created_path.display()
        );
    }

    pub fn show(&mut self) {
        warn!("{}", error_text(false));
    }

    pub fn hide(&mut self) {}

    pub fn advance_animations(&mut self) {}

    pub fn are_animations_ongoing(&self) -> bool {
        false
    }

    pub fn render<R: NiriRenderer>(
        &self,
        _renderer: &mut R,
        _output: &Output,
    ) -> Option<PrimaryGpuTextureRenderElement> {
        None
    }
}

pub fn error_text(_markup: bool) -> String {
    "Failed to parse the config file. Run `hyprlume-comp validate` to see the errors.".into()
}
