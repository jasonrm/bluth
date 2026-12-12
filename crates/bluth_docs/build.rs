use bluth_assets::AssetBuild;

fn main() {
    AssetBuild {
        url_prefix: "/assets".to_string(),
        append_css: vec![bluth_ui::STYLESHEET.into()],
        ..AssetBuild::default()
    }
    .emit_from_env()
    .expect("generate bluth_docs static assets");
}
