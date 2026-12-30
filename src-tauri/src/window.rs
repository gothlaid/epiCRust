//! The "glass window" effect: the system blurs what is behind the window and
//! the frontend paints translucent surfaces on top.

use tauri::{
    utils::config::WindowEffectsConfig,
    window::{Effect, EffectState, EffectsBuilder},
    WebviewWindow,
};

use crate::error::Result;

pub fn set_glass(window: &WebviewWindow, enabled: bool) -> Result<()> {
    let effects: Option<WindowEffectsConfig> = enabled.then(|| {
        EffectsBuilder::new()
            .effect(platform_effect())
            .state(EffectState::Active)
            .build()
    });
    window.set_effects(effects)?;
    Ok(())
}

#[cfg(windows)]
fn platform_effect() -> Effect {
    // Acrylic makes dragging lag on Windows 10, and Blur does the same on
    // Windows 11, so each gets the other one.
    const WINDOWS_11: u32 = 22000;
    if windows_version::OsVersion::current().build >= WINDOWS_11 {
        Effect::Acrylic
    } else {
        Effect::Blur
    }
}

/// Linux has no common blur API: the window is see-through without blur.
#[cfg(not(windows))]
fn platform_effect() -> Effect {
    Effect::UnderWindowBackground
}
