use axum::{Router, http::StatusCode, response::IntoResponse};
use bluth::datastar::{On, PatchSignals, SseEvents};
use bluth::{Element, Endpoint, Html, Route, RouteParams, Signal, Signals};
use bluth_ui::{
    Button, CardTitle, CommandGroup, CommandItem, CommandPanel, Dialog, Field, Popover,
    PopoverAlign, Select, SelectOption, Sheet, SheetBody, SheetFooter, SheetHeader, SheetSide,
    SheetSize, Switch,
};

use super::Line;

#[derive(Route)]
#[route(POST "/ui/gallery/open")]
struct OpenUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/close")]
struct CloseUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/commands")]
struct CommandsUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/cancel")]
struct CancelUrl;

#[derive(Route)]
#[route(POST "/ui/gallery/alerts/{enabled}")]
struct AlertsUrl {
    enabled: bool,
}

#[derive(Default, Signals)]
struct Options {
    expanded: bool,
    placement: bool,
    alerts: bool,
    left: bool,
    width: String,
    query: String,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-4")]
struct Controls<C: Html> {
    #[attr(signals)]
    options: Options,
    #[el]
    content: C,
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap items-end gap-3")]
struct SheetControls<C: Html>(C);

type Action<R> = Button<&'static str, On<R>>;
type Command = CommandItem<&'static str, On<AlertsUrl>>;
type Commands = CommandPanel<CommandGroup<(Command, CommandItem, Command)>>;

#[derive(Element)]
struct Details {
    #[el]
    title: SheetHeader<CardTitle, Action<CloseUrl>>,
    #[el]
    body: SheetBody<Preferences>,
    #[el]
    footer: SheetFooter<Action<CommandsUrl>>,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-4")]
struct Preferences {
    #[el]
    alerts: Switch,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    description: &'static str,
    #[el]
    events: Vec<Event>,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-1")]
struct Event {
    #[el(strong, class = "text-bui-sm")]
    name: &'static str,
    #[el(span, class = "text-bui-sm text-bui-muted")]
    description: &'static str,
}

impl Details {
    const DIALOG: Dialog<Sheet<Self>, CloseUrl> =
        Dialog::new("details", "Export details", CloseUrl);
    const COMMANDS: Dialog<Commands, CancelUrl> =
        Dialog::new("export-commands", "Alert commands", CancelUrl);
}

pub(super) fn preview() -> impl Html {
    let placement = Popover {
        align: PopoverAlign::End,
        ..Popover::new(
            Options::PLACEMENT,
            "Placement",
            Switch::new(Options::LEFT, "Open from left"),
        )
    };
    let alerts = Popover::new(
        Options::EXPANDED,
        "Options",
        Switch::new(Options::ALERTS, "Export alerts"),
    );
    let width = Select::new(
        Options::WIDTH,
        (
            SelectOption::new("sm", "Small"),
            SelectOption::new("md", "Medium"),
            SelectOption::new("lg", "Large"),
            SelectOption::new("full", "Full width"),
        ),
    );
    Controls {
        options: Options {
            width: "md".into(),
            ..Options::default()
        },
        content: (
            Line((alerts, placement)),
            SheetControls((
                Field::new("Sheet width", width),
                Button::action(OpenUrl, "Open sheet"),
            )),
            Details::DIALOG,
            Details::COMMANDS,
        ),
    }
}

async fn open(Signal(options): Signal<Options>) -> Result<impl IntoResponse, StatusCode> {
    let size = match options.width.as_str() {
        "sm" => SheetSize::Sm,
        "md" => SheetSize::Md,
        "lg" => SheetSize::Lg,
        "full" => SheetSize::Full,
        _ => return Err(StatusCode::BAD_REQUEST),
    };
    let side = if options.left {
        SheetSide::Left
    } else {
        SheetSide::Right
    };
    let details = Details {
        title: SheetHeader::new(
            CardTitle("Export details"),
            Button::action(CloseUrl, "Close"),
        ),
        body: SheetBody::new(Preferences {
            alerts: Switch::new(Options::ALERTS, "Export alerts"),
            description: "Use the switch here or choose a command below. Both update the same preference as the Options popover.",
            events: vec![
                Event {
                    name: "Queued",
                    description: "A scheduled export is waiting to start.",
                },
                Event {
                    name: "Ready",
                    description: "The file is available for download.",
                },
                Event {
                    name: "Failed",
                    description: "The export stopped before the file was created.",
                },
                Event {
                    name: "Expiring",
                    description: "The file will be removed in 24 hours.",
                },
            ],
        }),
        footer: SheetFooter::new(Button::action(CommandsUrl, "Alert commands")),
    };
    Ok(Details::DIALOG.patch(Some(Sheet {
        side,
        size,
        ..Sheet::new(details)
    })))
}

async fn commands() -> impl IntoResponse {
    let group = CommandGroup {
        heading: "Export alerts",
        items: (
            CommandItem::action(AlertsUrl { enabled: true }, "Enable alerts"),
            CommandItem {
                disabled: true,
                ..CommandItem::new("Schedule alerts")
            },
            CommandItem::action(AlertsUrl { enabled: false }, "Disable alerts"),
        ),
    };
    SseEvents((
        PatchSignals::new((Options::QUERY, "")),
        Details::COMMANDS.patch(Some(CommandPanel::new(Options::QUERY, group))),
    ))
}

async fn alerts(RouteParams(AlertsUrl { enabled }): RouteParams<AlertsUrl>) -> impl IntoResponse {
    SseEvents((
        PatchSignals::new((Options::ALERTS, enabled)),
        Details::COMMANDS.patch(None),
    ))
}

async fn cancel() -> impl IntoResponse {
    Details::COMMANDS.patch(None)
}

async fn close() -> impl IntoResponse {
    Details::DIALOG.patch(None)
}

pub(super) fn router() -> Router {
    Endpoint::<OpenUrl>::router(open)
        .merge(Endpoint::<CloseUrl>::router(close))
        .merge(Endpoint::<CommandsUrl>::router(commands))
        .merge(Endpoint::<CancelUrl>::router(cancel))
        .merge(Endpoint::<AlertsUrl>::router(alerts))
}
