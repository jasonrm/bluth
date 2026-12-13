use bluth_assets::AssetBuild;

fn main() {
    AssetBuild {
        url_prefix: "/assets".to_string(),
        append_css: vec![
            bluth_ui::STYLESHEET.into(),
            "body:has(main > .ui-example) { background: var(--bui-bg); color: var(--bui-fg); font-family: var(--bui-font-sans); } \
             #gallery a[aria-current=location] { background: var(--bui-secondary); color: var(--bui-fg); } \
             .gallery-roomy { --bui-height-md: 3rem; --bui-height-sm: 2.5rem; } \
             @media (max-width: 36rem) { main:has(> .ui-example) { padding: 1.5rem 0.75rem; } }".into(),
        ],
        ..AssetBuild::default()
    }
    .emit_from_env()
    .expect("generate bluth_docs static assets");
}
