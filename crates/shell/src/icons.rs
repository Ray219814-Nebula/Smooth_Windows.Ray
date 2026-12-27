//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// The picture of the Windows account that is in use.
pub const ACCOUNT: &str = "account:";

/// The GitHub mark, in the shade that reads on the current theme.
pub const GITHUB: &str = "github:";

/// Kaggle's K mark.
pub const KAGGLE: &str = "kaggle:";

/// Slow; runs on a worker thread.
pub fn load(key: &str) -> Option<Pixels> {
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if key == ACCOUNT {
        return apps::account_picture();
    }
    if let Some(shade) = key.strip_prefix(GITHUB) {
        // The mark came from GitHub's own favicon and was recoloured for the two themes.
        let bytes: &[u8] = match shade {
            "black" => include_bytes!("../res/github-black.png"),
            _ => include_bytes!("../res/github-white.png"),
        };
        return image::decode(bytes, 32).ok();
    }
    if key == KAGGLE {
        return image::decode(include_bytes!("../res/kaggle.png"), 64).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    apps::icon(key, SIZE.load(Relaxed)).or_else(|| apps::sender_icon(key))
}
