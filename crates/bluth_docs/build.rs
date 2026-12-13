use bluth_assets::AssetBuild;

#[path = "src/ui/gallery/style.rs"]
mod gallery;
#[path = "src/ui/gallery/playground/punched.rs"]
mod punched;

fn main() {
    AssetBuild {
        url_prefix: "/assets".to_string(),
        append_css: vec![
            bluth_ui::STYLESHEET.into(),
            punched::RULES.into(),
            gallery::RULES.into(),
            "body:has(main > .ui-example) { background: var(--bui-bg); color: var(--bui-fg); font-family: var(--bui-font-sans); } \
             @media (max-width: 36rem) { main:has(> .ui-example) { padding: 1.5rem 0.75rem; } }".into(),
        ],
        ..AssetBuild::default()
    }
    .emit_from_env()
    .expect("generate bluth_docs static assets");
}
