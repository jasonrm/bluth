use std::path::PathBuf;

use bluth_assets::AssetBuild;

#[path = "src/button/style.rs"]
mod button;
#[path = "src/command/style.rs"]
mod command;
#[path = "src/disclosure/style.rs"]
mod disclosure;
#[path = "src/form/style.rs"]
mod form;
#[path = "src/modal/style.rs"]
mod modal;
#[path = "src/popover/style.rs"]
mod popover;
#[path = "src/table/style.rs"]
mod table;
#[path = "build/theme.rs"]
mod theme;
#[path = "src/toolbar/style.rs"]
mod toolbar;

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo build directory"));
    AssetBuild {
        preflight: false,
        include_datastar: false,
        prepend_css: vec![theme::TOKENS.into()],
        append_css: vec![
            theme::SHARED.into(),
            button::RULES.into(),
            command::RULES.into(),
            form::RULES.into(),
            disclosure::RULES.into(),
            modal::RULES.into(),
            popover::RULES.into(),
            table::RULES.into(),
            toolbar::RULES.into(),
        ],
        ..AssetBuild::default()
    }
    .emit_with_shortcuts(&out, theme::UTILITIES)
    .expect("generate bluth_ui stylesheet");
}
