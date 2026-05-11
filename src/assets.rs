//! Static asset handling: mirror files from `content/` into `dist/`,
//! plus the concatenated stylesheet shipped inline on every page.

use anyhow::Result;
use std::fs;
use std::path::Path;

/// The site's complete inline stylesheet, assembled at compile time from
/// the layered files under `src/styles/`. Order matters — tokens first
/// (define custom properties), then base (low-specificity universals),
/// then the legacy monolith (component / layout / page rules).
///
/// All four page renderers (`page.rs`, `role_page.rs`, `section_page.rs`,
/// `step_page.rs`) embed this string verbatim in their `<style>` block.
/// Phase 3b can further split `legacy.css` into component files; the
/// concat order would then expand here without consumer changes.
pub const STYLESHEET: &str = concat!(
    include_str!("styles/tokens.css"),
    "\n",
    include_str!("styles/base.css"),
    "\n",
    include_str!("styles/legacy.css"),
    "\n",
    // v2 chrome styles. Always concatenated; only applies when the v2
    // chrome DOM (header.coe-header / footer.coe-footer) is rendered.
    include_str!("styles/chrome-v2.css"),
    "\n",
    // PDF-first surfaces: standalone Manual Index page and the sticky
    // sidebar TOC on manual.html. Both consume manual_index.toml.
    include_str!("styles/pdf-index.css"),
);

pub fn mirror(src: &str, dst: &str) -> Result<()> {
    if Path::new(src).exists() {
        fs::copy(src, dst)?;
    }
    Ok(())
}

/// Mirror a list of (src, dst) pairs. Missing sources are silently skipped.
pub fn mirror_all(pairs: &[(&str, &str)]) -> Result<()> {
    for (src, dst) in pairs {
        mirror(src, dst)?;
    }
    Ok(())
}

/// Mirror an entire directory tree (non-recursive — mirrors top-level files only).
/// Used for `content/images/` → `dist/images/`. Creates the destination dir if absent.
pub fn mirror_dir(src_dir: &str, dst_dir: &str) -> Result<usize> {
    let src = Path::new(src_dir);
    if !src.is_dir() {
        return Ok(0);
    }
    fs::create_dir_all(dst_dir)?;
    let mut count = 0usize;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name();
            let dst = Path::new(dst_dir).join(&name);
            fs::copy(&path, &dst)?;
            count += 1;
        }
    }
    Ok(count)
}
