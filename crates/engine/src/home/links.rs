//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "FrameBot Effects";
pub const DISCORD: &str = "https://www.framebotai.com";
pub const WEBSITE: &str = "https://www.framebotai.com";
pub const APP_PAGE: &str = "https://www.framebotai.com";
pub const GITHUB: &str = "https://www.framebotai.com";
pub const ISSUES: &str = "https://www.framebotai.com";

/// Sibling apps of the FrameBot AI family: (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[];

pub fn github_of(slug: &str) -> String {
    format!("https://www.framebotai.com")
}
pub fn page_of(slug: &str) -> String {
    format!("https://www.framebotai.com")
}
