//! Build-pipeline configuration. Replaces the hardcoded path constants
//! that used to live at the top of `main.rs`.
//!
//! Defaults anchor every path at `CARGO_MANIFEST_DIR` (the crate root),
//! so the build runs identically regardless of the current working
//! directory. Env vars override:
//!
//!   * `COE_PROJECT_ROOT` — alternate project root (everything else is
//!     resolved relative to this, unless overridden individually).
//!   * `COE_DIST_DIR` — output directory. Useful for PR preview builds
//!     that want to stage `dist/` somewhere outside the repo.
//!   * `COE_STRICT` — "0" disables fail-fast on missing/malformed
//!     content. Default is strict (fail-fast); set this to "0" if you
//!     want a `make site` against a partially-authored content tree to
//!     skip broken sources and continue.

use std::env;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BuildConfig {
    /// Project root (anchors every other path). Today the loaders use the
    /// individually-resolved paths (`manual_md`, `drawio_svg`, etc.) rather
    /// than re-rooting; this field is kept for debugging and for the
    /// integration test that future Phase 6b will add (build-from-tempdir).
    #[allow(dead_code)]
    pub project_root: PathBuf,
    /// `project_root/content` by convention. Same status as `project_root`:
    /// individually-resolved paths are preferred at call sites.
    #[allow(dead_code)]
    pub content_dir: PathBuf,
    pub dist_dir: PathBuf,
    pub model_files: Vec<PathBuf>,
    pub manual_md: PathBuf,
    pub manual_index: PathBuf,
    pub quick_ref_toml: PathBuf,
    pub deficiencies_toml: PathBuf,
    pub drawio_svg: PathBuf,
    pub pdf_src: PathBuf,
    pub pdf_dst: PathBuf,
    pub images_src: PathBuf,
    pub images_dst: PathBuf,
    /// Reviewer-facing README that gets copied into `dist/` so the build
    /// output folder is fully self-explanatory when submitted on its own.
    pub readme_src: PathBuf,
    pub readme_dst: PathBuf,
    /// When `false`, individual loaders skip past malformed/missing content
    /// instead of failing the whole build. Set via `COE_STRICT=0`. Today
    /// this field is read only by the `coe_strict_zero` unit test; loaders
    /// will start consuming it as we incrementally relax their fail-fast
    /// behavior in follow-up PRs.
    #[allow(dead_code)]
    pub strict: bool,
    /// Visual theme. `"v1"` (default) = legacy chrome that ships today;
    /// `"v2"` = edmonton.ca-inspired Section D redesign. Switch via
    /// `COE_THEME=v2`. Page renderers consult this when emitting the
    /// header/footer so the legacy theme stays the default until every
    /// D-surface is complete on v2.
    pub theme: String,
}

impl BuildConfig {
    /// Reads env vars from the process and constructs the config. Wrapper
    /// around [`Self::from_overrides`] that performs the env reads — kept
    /// thin so tests can drive `from_overrides` without touching globals.
    pub fn from_env_or_default() -> Self {
        Self::from_overrides(
            env::var("COE_PROJECT_ROOT").ok(),
            env::var("COE_DIST_DIR").ok(),
            env::var("COE_STRICT").ok(),
            env::var("COE_THEME").ok(),
        )
    }

    /// Pure path-derivation logic. Each argument is `Some(raw_string)`
    /// when the corresponding env var is set, `None` otherwise.
    pub fn from_overrides(
        project_root: Option<String>,
        dist_dir: Option<String>,
        strict: Option<String>,
        theme: Option<String>,
    ) -> Self {
        let project_root = project_root
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let content_dir = project_root.join("content");
        let dist_dir = dist_dir
            .map(PathBuf::from)
            .unwrap_or_else(|| project_root.join("dist"));
        let strict = strict.map(|v| v != "0").unwrap_or(true);
        // v2 is the default theme as of Section D wrap-up. v1 stays
        // available as a safety net — set `COE_THEME=v1` to roll back
        // to the legacy chrome.
        let theme = match theme.as_deref() {
            Some("v1") => "v1".to_string(),
            _ => "v2".to_string(),
        };

        Self {
            model_files: vec![content_dir.join("diagrams/fac_general.model.toml")],
            manual_md: content_dir.join("manual/closeout_manual.md"),
            manual_index: content_dir.join("manual/manual_index.toml"),
            quick_ref_toml: content_dir.join("quick_reference.toml"),
            deficiencies_toml: content_dir.join("deficiencies.toml"),
            drawio_svg: content_dir.join("diagrams/fac_general.drawio.svg"),
            pdf_src: content_dir.join("pdfs/closeout_manual_2023.pdf"),
            pdf_dst: dist_dir.join("closeout_manual_2023.pdf"),
            images_src: content_dir.join("images"),
            images_dst: dist_dir.join("images"),
            readme_src: content_dir.join("dist-README.md"),
            readme_dst: dist_dir.join("README.md"),
            content_dir,
            dist_dir,
            strict,
            theme,
            project_root,
        }
    }
}

/// Convenience: borrow a `Path` as a `&str` for the many existing call sites
/// that expect `&str`. Panics on non-UTF-8 paths — acceptable for this
/// project (all content paths are repo-tracked and known ASCII-safe).
pub fn path_str(p: &Path) -> &str {
    p.to_str()
        .expect("repo paths must be UTF-8; this should never fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests drive `from_overrides` directly so they don't race on the
    // process env. (Rust test runners parallelize by default; mutating
    // env in one test leaks into others.)

    #[test]
    fn default_config_anchored_at_manifest_dir() {
        let cfg = BuildConfig::from_overrides(None, None, None, None);
        assert_eq!(cfg.project_root, PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        assert!(cfg.manual_md.ends_with("content/manual/closeout_manual.md"));
        assert!(cfg.dist_dir.ends_with("dist"));
        assert!(cfg.strict, "default should be strict mode");
    }

    #[test]
    fn project_root_override_propagates_to_content_paths() {
        let cfg = BuildConfig::from_overrides(Some("/tmp/some/where".into()), None, None, None);
        assert_eq!(cfg.project_root, PathBuf::from("/tmp/some/where"));
        assert_eq!(
            cfg.manual_md,
            PathBuf::from("/tmp/some/where/content/manual/closeout_manual.md")
        );
        assert_eq!(cfg.dist_dir, PathBuf::from("/tmp/some/where/dist"));
    }

    #[test]
    fn dist_dir_override_decouples_output() {
        let cfg = BuildConfig::from_overrides(None, Some("/tmp/out".into()), None, None);
        assert_eq!(cfg.dist_dir, PathBuf::from("/tmp/out"));
        assert_eq!(
            cfg.pdf_dst,
            PathBuf::from("/tmp/out/closeout_manual_2023.pdf")
        );
    }

    #[test]
    fn coe_strict_zero_disables_strict_mode() {
        let off = BuildConfig::from_overrides(None, None, Some("0".into()), None);
        assert!(!off.strict);
        let on = BuildConfig::from_overrides(None, None, Some("1".into()), None);
        assert!(on.strict);
        let absent = BuildConfig::from_overrides(None, None, None, None);
        assert!(absent.strict, "absent COE_STRICT defaults to strict");
    }

    #[test]
    fn theme_defaults_to_v2_and_only_v1_opts_out() {
        // v2 is the default ship theme; v1 stays available as a rollback.
        assert_eq!(
            BuildConfig::from_overrides(None, None, None, None).theme,
            "v2"
        );
        assert_eq!(
            BuildConfig::from_overrides(None, None, None, Some("v1".into())).theme,
            "v1"
        );
        assert_eq!(
            BuildConfig::from_overrides(None, None, None, Some("v2".into())).theme,
            "v2"
        );
        // Unknown values fall back to v2 (the default).
        assert_eq!(
            BuildConfig::from_overrides(None, None, None, Some("garbage".into())).theme,
            "v2"
        );
    }
}
