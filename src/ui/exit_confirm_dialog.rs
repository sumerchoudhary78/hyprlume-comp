//! Delegated to `hyprlume-shell` (GPUI Power & Session confirmation modal).
//!
//! `hyprlume-comp` never renders a built-in Cairo/Pango exit confirmation dialog;
//! `can_show()` returns `false` so session exit is handled cleanly by `hyprlume-shell`.

use std::cell::RefCell;
use std::rc::Rc;

use niri_config::Config;
use smithay::backend::renderer::element::utils::RescaleRenderElement;
use smithay::output::Output;

use crate::animation::Clock;
use crate::niri_render_elements;
use crate::render_helpers::primary_gpu_texture::PrimaryGpuTextureRenderElement;
use crate::render_helpers::renderer::NiriRenderer;
use crate::render_helpers::solid_color::SolidColorRenderElement;

pub struct ExitConfirmDialog;

niri_render_elements! {
    ExitConfirmDialogRenderElement => {
        Texture = RescaleRenderElement<PrimaryGpuTextureRenderElement>,
        SolidColor = SolidColorRenderElement,
    }
}

impl ExitConfirmDialog {
    pub fn new(_clock: Clock, _config: Rc<RefCell<Config>>) -> Self {
        Self
    }

    pub fn can_show(&self) -> bool {
        false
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

    pub fn advance_animations(&mut self) {}

    pub fn are_animations_ongoing(&self) -> bool {
        false
    }

    pub fn render<R: NiriRenderer>(
        &self,
        _renderer: &mut R,
        _output: &Output,
        _push: &mut dyn FnMut(ExitConfirmDialogRenderElement),
    ) {
    }
}

#[cfg(feature = "dbus")]
pub fn a11y_node() -> accesskit::Node {
    let mut node = accesskit::Node::new(accesskit::Role::AlertDialog);
    node.set_label("Exit hyprlume-comp");
    node.set_modal();
    node
}
