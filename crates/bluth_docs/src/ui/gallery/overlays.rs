use axum::{Router, response::IntoResponse};
use bluth::{Element, Endpoint, Html, Route, Signals};
use bluth_ui::{Button, CardTitle, Dialog, Popover, Sheet, SheetBody, SheetHeader, Switch};

#[derive(Route)]
#[route(POST "/ui/gallery/open")]
struct OpenUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/close")]
struct CloseUrl;

#[derive(Default, Signals)]
struct Options {
    expanded: bool,
    alerts: bool,
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap items-center gap-3")]
struct Controls<C: Html> {
    #[attr(signals)]
    options: Options,
    #[el]
    content: C,
}

#[derive(Element)]
struct Details {
    #[el]
    title: SheetHeader<CardTitle, Button<&'static str, bluth::datastar::On<CloseUrl>>>,
    #[el]
    body: SheetBody<&'static str>,
}

impl Details {
    const DIALOG: Dialog<Sheet<Self>, CloseUrl> =
        Dialog::new("details", "Export details", CloseUrl);
}

pub(super) fn preview() -> impl Html {
    Controls {
        options: Options::default(),
        content: (
            Popover::new(
                Options::EXPANDED,
                "Options",
                Switch::new(Options::ALERTS, "Export alerts"),
            ),
            Button::action(OpenUrl, "Open sheet"),
            Details::DIALOG,
        ),
    }
}

async fn open() -> impl IntoResponse {
    Details::DIALOG.patch(Some(Sheet::new(Details {
        title: SheetHeader::new(
            CardTitle("Export details"),
            Button::action(CloseUrl, "Close"),
        ),
        body: SheetBody::new("The latest export contains 7 days of traffic data."),
    })))
}

async fn close() -> impl IntoResponse {
    Details::DIALOG.patch(None)
}

pub(super) fn router() -> Router {
    Endpoint::<OpenUrl>::router(open).merge(Endpoint::<CloseUrl>::router(close))
}
