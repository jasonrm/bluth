use bluth::Html;
use bluth_ui::{TabBar, TabLink};

pub(super) fn preview() -> impl Html {
    TabBar::new((
        TabLink::new("#forms", "Forms"),
        TabLink::new("#collections", "Collections"),
        TabLink::new("#applications", "Applications"),
    ))
}
