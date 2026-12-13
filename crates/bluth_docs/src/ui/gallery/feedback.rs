use std::time::Duration;

use axum::{Router, response::IntoResponse};
use bluth::datastar::{On, PatchSignals, SseEvents, Target};
use bluth::{Element, Endpoint, Html, Route, Signal, Signals};
use bluth_ui::{
    Alert, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapsible,
    EmptyState, LoadingState, Pending, Toast, ToastContent, ToastSlot,
};

use super::Line;

#[derive(Route)]
#[route(POST "/ui/gallery/export")]
struct ExportUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/dismiss")]
struct DismissUrl;

#[derive(Default, Signals)]
struct Export {
    exporting: bool,
    completed: u32,
}

type Dismiss = Button<&'static str, On<DismissUrl>>;

#[derive(Element)]
#[el(div)]
struct Download {
    #[attr(signals)]
    #[default(Export::default())]
    signals: Export,
    #[el]
    action: Button<&'static str, On<ExportUrl>>,
    #[el]
    #[default(Download::SLOT)]
    toast: ToastSlot<String, Dismiss>,
}

impl Download {
    const SLOT: ToastSlot<String, Dismiss> = ToastSlot {
        target: Target::new("export-toast"),
        class: "w-max",
        toast: None,
    };
}

pub(super) fn preview() -> impl Html {
    (
        Line((
            Badge::new("Queued"),
            Badge {
                variant: BadgeVariant::Secondary,
                ..Badge::new("Draft")
            },
            Badge {
                variant: BadgeVariant::Outline,
                ..Badge::new("Archived")
            },
            Badge {
                variant: BadgeVariant::Info,
                ..Badge::new("Running")
            },
            Badge {
                variant: BadgeVariant::Warning,
                ..Badge::new("Delayed")
            },
            Badge {
                variant: BadgeVariant::Success,
                ..Badge::new("Complete")
            },
            Badge {
                variant: BadgeVariant::Destructive,
                ..Badge::new("Failed")
            },
        )),
        Collapsible::new(
            "Compare alert variants",
            [
                (AlertVariant::Default, "Default", "No export scheduled."),
                (
                    AlertVariant::Info,
                    "Info",
                    "Exports are available for 30 days.",
                ),
                (AlertVariant::Success, "Success", "Your export is ready."),
                (
                    AlertVariant::Warning,
                    "Warning",
                    "This export expires tomorrow.",
                ),
                (
                    AlertVariant::Destructive,
                    "Destructive",
                    "Export failed. Try again.",
                ),
            ]
            .map(|(variant, title, message)| Alert {
                variant,
                title: Some(title),
                ..Alert::new(message)
            }),
        ),
        Download::new(Button {
            pending: Some(Pending(Export::EXPORTING)),
            ..Button::action(ExportUrl, "Simulate export")
        }),
        Collapsible::new("Loading state", LoadingState::new("Loading exports…")),
        Collapsible::new(
            "Empty state",
            EmptyState::new("No exports", "Create a report to get started.", ()),
        ),
    )
}

async fn export(Signal(export): Signal<Export>) -> impl IntoResponse {
    tokio::time::sleep(Duration::from_millis(650)).await;
    let completed = export.completed.saturating_add(1);
    let message = match completed {
        1 => "Export complete.".to_owned(),
        n => format!("Export {n} complete."),
    };
    let toast = Toast {
        variant: AlertVariant::Success,
        action: Button {
            size: ButtonSize::Sm,
            variant: ButtonVariant::Outline,
            ..Button::action(DismissUrl, "Dismiss")
        },
        class: "",
        content: ToastContent::new(message),
    };
    SseEvents((
        PatchSignals::new((Export::COMPLETED, completed)),
        Download::SLOT.patch(Some(toast)),
    ))
}

async fn dismiss() -> impl IntoResponse {
    Download::SLOT.patch(None)
}

pub(super) fn router() -> Router {
    Endpoint::<ExportUrl>::router(export).merge(Endpoint::<DismissUrl>::router(dismiss))
}
