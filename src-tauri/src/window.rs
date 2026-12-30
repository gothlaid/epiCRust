//! The "glass window" effect, and the limits for windows with websites.

use tauri::{
    utils::config::WindowEffectsConfig,
    webview::NewWindowResponse,
    window::{Effect, EffectState, EffectsBuilder},
    Url, Window,
};

use crate::error::Result;

/// The system blurs what is behind the window and the frontend paints
/// translucent surfaces on top.
pub fn set_glass(window: &Window, enabled: bool) -> Result<()> {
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

/// Other addresses would start programs, such as the official launcher.
pub fn is_web_page(url: &Url) -> bool {
    matches!(url.scheme(), "https" | "about" | "blob" | "data")
}

pub fn allow_popup<R: tauri::Runtime>(url: &Url) -> NewWindowResponse<R> {
    if is_web_page(url) {
        NewWindowResponse::Allow
    } else {
        NewWindowResponse::Deny
    }
}
