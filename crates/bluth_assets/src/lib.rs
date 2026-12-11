use std::fmt;

use bluth::Element;

#[cfg(feature = "build")]
pub mod build;

#[cfg(feature = "build")]
pub use build::{AssetBuild, AssetSpec, GeneratedAsset, GeneratedAssets};

pub const DATASTAR_VERSION: &str = "1.0.5";
pub const DATASTAR_JS: &[u8] = include_bytes!("../assets/datastar.js");

pub const fn content_digest(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        index += 1;
    }
    hash
}

pub fn hex6(bytes: &[u8]) -> String {
    format!("{:06x}", content_digest(bytes) & 0x00ff_ffff)
}

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    MissingOutDir,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "asset I/O error: {err}"),
            Self::MissingOutDir => f.write_str("OUT_DIR environment variable is not set"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticAsset {
    pub name: &'static str,
    pub ext: &'static str,
    pub url: &'static str,
    pub etag: &'static str,
    pub content_type: &'static str,
    pub bytes: &'static [u8],
}

impl StaticAsset {
    pub fn file_name(&self) -> &'static str {
        self.url.rsplit('/').next().unwrap_or(self.url)
    }

    pub fn matches_path(&self, file_name: &str) -> bool {
        if file_name == self.file_name() {
            return true;
        }
        let Some((stem_with_hash, ext)) = file_name.rsplit_once('.') else {
            return false;
        };
        if ext != self.ext {
            return false;
        }
        let Some((stem, hash)) = stem_with_hash.rsplit_once('.') else {
            return false;
        };
        stem == self.name && !hash.is_empty()
    }

    #[cfg(feature = "axum")]
    pub fn response(self, headers: &axum::http::HeaderMap) -> axum::response::Response {
        use axum::http::{StatusCode, header};
        use axum::response::IntoResponse;

        let not_modified = headers
            .get(header::IF_NONE_MATCH)
            .and_then(|value| value.to_str().ok())
            == Some(self.etag);

        if not_modified {
            (
                StatusCode::NOT_MODIFIED,
                [
                    (header::ETAG, self.etag),
                    (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
                ],
                "",
            )
                .into_response()
        } else {
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, self.content_type),
                    (header::ETAG, self.etag),
                    (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
                ],
                self.bytes,
            )
                .into_response()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetCatalog {
    pub prefix: &'static str,
    pub assets: &'static [StaticAsset],
}

impl AssetCatalog {
    pub const fn new(prefix: &'static str, assets: &'static [StaticAsset]) -> Self {
        Self { prefix, assets }
    }

    pub fn find(&self, file_name: &str) -> Option<StaticAsset> {
        self.assets
            .iter()
            .copied()
            .find(|asset| asset.matches_path(file_name))
    }

    #[cfg(feature = "axum")]
    pub fn router<S>(self) -> axum::Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        use axum::extract::Path;
        use axum::http::{HeaderMap, StatusCode};
        use axum::response::IntoResponse;
        use axum::routing::get;

        let prefix = self.prefix.trim_end_matches('/');
        let pattern = format!("{prefix}/{{name}}");
        axum::Router::new().route(
            &pattern,
            get(move |Path(name): Path<String>, headers: HeaderMap| async move {
                match self.find(&name) {
                    Some(asset) => asset.response(&headers),
                    None => (StatusCode::NOT_FOUND, "asset not found").into_response(),
                }
            }),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Element)]
#[el(link, rel = "stylesheet")]
pub struct StylesheetLink {
    #[attr(href)]
    pub href: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Element)]
#[el(script, type = "module")]
pub struct ScriptModule {
    #[attr(src)]
    pub src: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CSS: StaticAsset = StaticAsset {
        name: "styles",
        ext: "css",
        url: "/static/styles.123abc.css",
        etag: "\"123abc\"",
        content_type: "text/css; charset=utf-8",
        bytes: b"body{margin:0}",
    };

    const TEST_JS: StaticAsset = StaticAsset {
        name: "datastar",
        ext: "js",
        url: "/static/datastar.abcdef.js",
        etag: "\"abcdef\"",
        content_type: "application/javascript; charset=utf-8",
        bytes: DATASTAR_JS,
    };

    const TEST_CATALOG: AssetCatalog = AssetCatalog::new("/static", &[TEST_CSS, TEST_JS]);

    #[test]
    fn bundled_datastar_js_is_present_and_digest_is_deterministic() {
        let header = std::str::from_utf8(&DATASTAR_JS[..32]).expect("utf8 header");
        assert!(header.contains(DATASTAR_VERSION));
        assert_eq!(hex6(b"hello"), hex6(b"hello"));
        assert_eq!(hex6(b"hello").len(), 6);
        assert_eq!(TEST_CATALOG.find("styles.123abc.css"), Some(TEST_CSS));
        assert_eq!(TEST_CATALOG.find("datastar.abcdef.js"), Some(TEST_JS));
        assert_eq!(TEST_CATALOG.find("missing.000000.css"), None);
    }

    #[test]
    fn head_elements_render_typed_tags() {
        let css = StylesheetLink { href: TEST_CSS.url };
        let js = ScriptModule { src: TEST_JS.url };
        assert_eq!(
            css.to_string(),
            r#"<link rel="stylesheet" href="/static/styles.123abc.css">"#
        );
        assert_eq!(
            js.to_string(),
            r#"<script type="module" src="/static/datastar.abcdef.js"></script>"#
        );
    }

    #[cfg(feature = "axum")]
    #[tokio::test]
    async fn catalog_router_serves_immutable_assets_and_not_modified() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode, header};
        use tower::ServiceExt;

        let app: axum::Router = TEST_CATALOG.router();

        let resp = app
            .clone()
            .oneshot(
                Request::get("/static/styles.123abc.css")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(resp.headers()[header::CONTENT_TYPE], "text/css; charset=utf-8");
        assert_eq!(resp.headers()[header::ETAG], "\"123abc\"");
        assert_eq!(
            resp.headers()[header::CACHE_CONTROL],
            "public, max-age=31536000, immutable"
        );

        let not_modified = app
            .clone()
            .oneshot(
                Request::get("/static/styles.123abc.css")
                    .header(header::IF_NONE_MATCH, "\"123abc\"")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(not_modified.status(), StatusCode::NOT_MODIFIED);

        let missing = app
            .oneshot(
                Request::get("/static/unknown.000000.css")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }
}
