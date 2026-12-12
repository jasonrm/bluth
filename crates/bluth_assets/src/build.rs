use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{DATASTAR_JS, Error, hex6};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSpec {
    pub name: String,
    pub ext: String,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

impl AssetSpec {
    pub fn css(name: impl Into<String>, css: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            ext: "css".to_string(),
            content_type: "text/css; charset=utf-8",
            bytes: css.into(),
        }
    }

    pub fn js(name: impl Into<String>, js: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            ext: "js".to_string(),
            content_type: "application/javascript; charset=utf-8",
            bytes: js.into(),
        }
    }

    pub fn datastar() -> Self {
        Self::js("datastar", DATASTAR_JS.to_vec())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedAsset {
    pub ident: String,
    pub name: String,
    pub ext: String,
    pub file_name: String,
    pub url: String,
    pub etag: String,
    pub content_type: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedAssets {
    pub generated_rs: PathBuf,
    pub assets: Vec<GeneratedAsset>,
    pub scanned_files: usize,
}

impl GeneratedAssets {
    pub fn url(&self, name: &str) -> Option<&str> {
        self.assets
            .iter()
            .find(|asset| asset.name == name)
            .map(|asset| asset.url.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct AssetBuild {
    pub url_prefix: String,
    pub scan_dirs: Vec<PathBuf>,
    pub prepend_css: Vec<String>,
    pub append_css: Vec<String>,
    pub preflight: bool,
    pub minify_css: bool,
    pub include_datastar: bool,
    pub emit_rerun_directives: bool,
    pub extra_assets: Vec<AssetSpec>,
}

impl Default for AssetBuild {
    fn default() -> Self {
        Self {
            url_prefix: "/static".to_string(),
            scan_dirs: vec![PathBuf::from("src")],
            prepend_css: Vec::new(),
            append_css: Vec::new(),
            preflight: true,
            minify_css: true,
            include_datastar: true,
            emit_rerun_directives: true,
            extra_assets: Vec::new(),
        }
    }
}

impl AssetBuild {
    pub fn emit_from_env(&self) -> Result<GeneratedAssets, Error> {
        let out_dir = std::env::var_os("OUT_DIR").ok_or(Error::MissingOutDir)?;
        self.emit(Path::new(&out_dir))
    }

    pub fn emit(&self, out_dir: &Path) -> Result<GeneratedAssets, Error> {
        self.emit_with_shortcuts(out_dir, &[])
    }

    /// Generate assets with named encre-css utilities, e.g. theme token aliases.
    pub fn emit_with_shortcuts(
        &self,
        out_dir: &Path,
        shortcuts: &[(&'static str, &'static str)],
    ) -> Result<GeneratedAssets, Error> {
        let assets_dir = out_dir.join("assets");
        fs::create_dir_all(&assets_dir)?;

        let mut rust_files = Vec::new();
        for dir in &self.scan_dirs {
            if self.emit_rerun_directives {
                println!("cargo:rerun-if-changed={}", dir.display());
            }
            collect_rust_files(dir, self.emit_rerun_directives, &mut rust_files)?;
        }
        rust_files.sort();

        let mut sources = Vec::with_capacity(rust_files.len());
        for path in &rust_files {
            sources.push(fs::read_to_string(path)?);
        }

        let utility_css = if sources.is_empty() {
            String::new()
        } else {
            let mut config = encre_css::Config::default();
            for &(name, utilities) in shortcuts {
                config.shortcuts.add(name, utilities);
            }
            if !self.preflight {
                config.preflight = encre_css::Preflight::None;
            }
            encre_css::generate(sources.iter().map(String::as_str), &config)
        };

        let mut combined_css = String::new();
        for chunk in &self.prepend_css {
            combined_css.push_str(chunk);
            combined_css.push('\n');
        }
        combined_css.push_str(&utility_css);
        for chunk in &self.append_css {
            combined_css.push('\n');
            combined_css.push_str(chunk);
        }

        let final_css = if self.minify_css {
            minifier::css::minify(&combined_css)
                .map(|m| m.to_string())
                .unwrap_or(combined_css)
        } else {
            combined_css
        };

        let mut specs = Vec::new();
        specs.push(AssetSpec::css("styles", final_css.into_bytes()));
        if self.include_datastar {
            specs.push(AssetSpec::datastar());
        }
        specs.extend(self.extra_assets.iter().cloned());

        let prefix = self.url_prefix.trim_end_matches('/');
        let mut generated = Vec::with_capacity(specs.len());
        for spec in specs {
            let hash = hex6(&spec.bytes);
            let file_name = format!("{}.{}", spec.name, spec.ext);
            let url = format!("{prefix}/{}.{hash}.{}", spec.name, spec.ext);
            let etag = format!("\"{hash}\"");
            fs::write(assets_dir.join(&file_name), &spec.bytes)?;
            generated.push(GeneratedAsset {
                ident: ident_upper(&spec.name),
                name: spec.name,
                ext: spec.ext,
                file_name,
                url,
                etag,
                content_type: spec.content_type,
            });
        }

        let mut code = String::new();
        for asset in &generated {
            let _ = writeln!(
                code,
                "pub const {}: bluth_assets::StaticAsset = bluth_assets::StaticAsset {{\n\
                     \x20   name: {:?},\n\
                     \x20   ext: {:?},\n\
                     \x20   url: {:?},\n\
                     \x20   etag: {:?},\n\
                     \x20   content_type: {:?},\n\
                     \x20   bytes: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/assets/{}\")),\n\
                 }};",
                asset.ident,
                asset.name,
                asset.ext,
                asset.url,
                asset.etag,
                asset.content_type,
                asset.file_name,
            );
        }
        let all_idents: Vec<&str> = generated.iter().map(|a| a.ident.as_str()).collect();
        let _ = writeln!(
            code,
            "pub const ALL: &[bluth_assets::StaticAsset] = &[{}];",
            all_idents.join(", ")
        );
        let _ = writeln!(
            code,
            "pub const CATALOG: bluth_assets::AssetCatalog = bluth_assets::AssetCatalog::new({:?}, ALL);",
            prefix
        );

        let generated_rs = assets_dir.join("generated.rs");
        fs::write(&generated_rs, code)?;

        Ok(GeneratedAssets {
            generated_rs,
            assets: generated,
            scanned_files: rust_files.len(),
        })
    }
}

fn collect_rust_files(
    dir: &Path,
    emit_rerun: bool,
    out: &mut Vec<PathBuf>,
) -> Result<(), std::io::Error> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, emit_rerun, out)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            if emit_rerun {
                println!("cargo:rerun-if-changed={}", path.display());
            }
            out.push(path);
        }
    }
    Ok(())
}

fn ident_upper(name: &str) -> String {
    name.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_build_scans_sources_bundles_datastar_and_emits_generated_rs() {
        let root = std::env::temp_dir().join(format!("bluth-assets-test-{}", std::process::id()));
        let src_dir = root.join("src");
        let out_dir = root.join("out");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&src_dir).expect("create src");
        fs::write(
            src_dir.join("page.rs"),
            r#"const CLASS: &str = "flex gap-4 text-sm";"#,
        )
        .expect("write page.rs");

        let result = AssetBuild {
            scan_dirs: vec![src_dir],
            prepend_css: vec![":root{--bg:#09090b}".to_string()],
            emit_rerun_directives: false,
            extra_assets: vec![AssetSpec::js("islands", b"console.log('ok')".to_vec())],
            ..AssetBuild::default()
        }
        .emit(&out_dir)
        .expect("emit assets");

        assert_eq!(result.scanned_files, 1);
        assert!(result.url("styles").expect("styles").starts_with("/static/styles."));
        assert!(result.url("datastar").expect("datastar").starts_with("/static/datastar."));
        assert!(result.url("islands").expect("islands").starts_with("/static/islands."));

        let css = fs::read_to_string(out_dir.join("assets/styles.css")).expect("read css");
        assert!(css.contains("--bg:#09090b"));
        assert!(css.contains(".flex"));
        assert!(css.contains(".gap-4"));

        let generated_rs = fs::read_to_string(&result.generated_rs).expect("read generated.rs");
        assert!(generated_rs.contains("pub const STYLES: bluth_assets::StaticAsset"));
        assert!(generated_rs.contains("pub const DATASTAR: bluth_assets::StaticAsset"));
        assert!(generated_rs.contains("pub const ISLANDS: bluth_assets::StaticAsset"));
        assert!(generated_rs.contains("pub const CATALOG: bluth_assets::AssetCatalog"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn asset_build_respects_preflight_flag() {
        let root = std::env::temp_dir().join(format!("bluth-assets-preflight-{}", std::process::id()));
        let src_dir = root.join("src");
        let out_dir = root.join("out");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&src_dir).expect("create src");
        fs::write(src_dir.join("page.rs"), r#"const C: &str = "flex gap-2";"#).expect("write");

        AssetBuild {
            scan_dirs: vec![src_dir],
            preflight: false,
            minify_css: false,
            emit_rerun_directives: false,
            ..AssetBuild::default()
        }
        .emit(&out_dir)
        .expect("emit");

        let css = fs::read_to_string(out_dir.join("assets/styles.css")).expect("read css");
        assert!(css.contains(".flex"));
        assert!(css.contains(".gap-2"));
        assert!(!css.contains("*,::before,::after") && !css.contains("*, ::before, ::after"));

        let _ = fs::remove_dir_all(&root);
    }
}
