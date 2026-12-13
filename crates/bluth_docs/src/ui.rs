//! An application composition: the domain owns the routes and the validation rule.
mod gallery;
mod jobs;
mod subscriptions;

pub use gallery::GalleryUrl;

use axum::{Router, response::IntoResponse};
use bluth::datastar::PatchSignals;
use bluth::{Element, Endpoint, Route, Signal, Signals, View};
use bluth_ui::{
    Button, Card, CardContent, CardHeader, CardTitle, Dialog, DialogBody, DialogFooter, InputKind,
    Modal, Pending, Popover, PopoverAlign, SliderInput, Switch, ValidatedField,
};

use crate::layout::AppLayout;

#[derive(Route)]
#[route(GET "/ui")]
pub struct UiUrl;

#[derive(Route)]
#[route(POST "/ui/validate")]
struct ValidateUrl;

#[derive(Route)]
#[route(POST "/ui/review")]
struct ReviewUrl;

#[derive(Route)]
#[route(POST "/ui/close")]
struct CloseUrl;

#[derive(Default, Signals)]
struct Preferences {
    email: String,
    email_error: String,
    options_open: bool,
    notifications: bool,
    days: i64,
    reviewing: bool,
}

#[derive(Element)]
#[el(section, class = "ui-example max-w-lg mx-auto")]
struct Settings<C: bluth::Html> {
    #[attr(signals)]
    #[default(Preferences { days: 7, ..Preferences::default() })]
    signals: Preferences,
    #[el]
    body: C,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-2 [overflow-wrap:anywhere]")]
struct Summary {
    #[el]
    title: CardTitle,
    #[el(p, class = "m-0")]
    address: String,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    delivery: String,
}

#[derive(Element)]
struct Review {
    #[el]
    body: DialogBody<Summary>,
    #[el]
    actions: DialogFooter<Button<&'static str, bluth::datastar::On<CloseUrl>>>,
}

impl Review {
    const DIALOG: Dialog<Modal<Self>, CloseUrl> =
        Dialog::new("review", "Review settings", CloseUrl);
}

async fn page(view: View<AppLayout>) -> impl IntoResponse {
    let options = Popover {
        align: PopoverAlign::End,
        ..Popover::new(
            Preferences::OPTIONS_OPEN,
            "Options",
            Switch::new(Preferences::NOTIFICATIONS, "Email notifications"),
        )
    };
    let email = ValidatedField {
        kind: InputKind::Email,
        placeholder: Some("you@example.com"),
        ..ValidatedField::new(
            "Email",
            Preferences::EMAIL,
            Preferences::EMAIL_ERROR,
            ValidateUrl,
        )
    };
    let frequency = SliderInput {
        slider_max: Some(14),
        ..SliderInput::new("Days between emails", Preferences::DAYS, 1, 30)
    };
    let review = Button {
        pending: Some(Pending(Preferences::REVIEWING)),
        ..Button::action(ReviewUrl, "Review settings")
    };
    view.page(
        "Component example",
        Settings::new((
            Card::new((
                CardHeader::new(CardTitle("Notification settings"), options),
                CardContent::new((email, frequency, review)),
            )),
            Review::DIALOG,
            bluth_ui::TextLink {
                class: "mt-4 mr-4",
                ..bluth_ui::TextLink::new(jobs::JobsUrl, "Live jobs")
            },
            bluth_ui::TextLink {
                class: "mt-4",
                ..bluth_ui::TextLink::new(subscriptions::SubscriptionsUrl, "Manage subscriptions")
            },
        )),
    )
}

impl Preferences {
    fn error(&self) -> &'static str {
        if self
            .email
            .split_once('@')
            .is_some_and(|(user, host)| !user.is_empty() && host.contains('.'))
        {
            ""
        } else {
            "Enter an email address with a domain."
        }
    }
}

async fn validate(Signal(settings): Signal<Preferences>) -> impl IntoResponse {
    PatchSignals::new((Preferences::EMAIL_ERROR, settings.error()))
}

async fn review(Signal(settings): Signal<Preferences>) -> axum::response::Response {
    let error = settings.error();
    if error.is_empty() {
        Review::DIALOG
            .patch(Some(Modal(Review {
                body: DialogBody::new(Summary {
                    title: CardTitle("Review settings"),
                    address: settings.email,
                    delivery: if settings.notifications {
                        format!("Email interval: {} days", settings.days)
                    } else {
                        "Email notifications are off".to_owned()
                    },
                }),
                actions: DialogFooter::new(Button::action(CloseUrl, "Close")),
            })))
            .into_response()
    } else {
        PatchSignals::new((Preferences::EMAIL_ERROR, error)).into_response()
    }
}

async fn close() -> impl IntoResponse {
    Review::DIALOG.patch(None)
}

pub fn router() -> Router {
    Router::new()
        .merge(gallery::router())
        .merge(subscriptions::router())
        .merge(jobs::router())
        .merge(Endpoint::<UiUrl>::router(page))
        .merge(Endpoint::<ValidateUrl>::router(validate))
        .merge(Endpoint::<ReviewUrl>::router(review))
        .merge(Endpoint::<CloseUrl>::router(close))
}
