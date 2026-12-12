//! A page-local sample. The server computes results; reloading resets subscriptions.
use crate::layout::AppLayout;
use axum::{Router, http::StatusCode, response::IntoResponse};
use bluth::datastar::{On, PatchElements, PatchSignals, SseEvents, Target};
use bluth::{Element, Endpoint, Html, Route, RouteParams, Signal, Signals, View};
use bluth_ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader,
    CardTitle, CommandGroup, CommandItem, CommandPanel, Confirmation, DataTable, Dialog, Form,
    Modal, Row, SearchField, Td, Th,
};

#[derive(Route)]
#[route(GET "/ui/subscriptions")]
pub(super) struct SubscriptionsUrl;

#[derive(Route)]
#[route(POST "/ui/subscriptions/search")]
struct SearchUrl;

#[derive(Route)]
#[route(POST "/ui/subscriptions/{id}/confirm")]
struct ConfirmUrl {
    id: usize,
}

#[derive(Route)]
#[route(POST "/ui/subscriptions/{id}/change/{paused}")]
struct ChangeUrl {
    id: usize,
    paused: bool,
}

#[derive(Route)]
#[route(POST "/ui/subscriptions/cancel")]
struct CancelUrl;

#[derive(Route)]
#[route(POST "/ui/subscriptions/commands")]
struct CommandsUrl;

#[derive(Route)]
#[route(POST "/ui/subscriptions/dismiss")]
struct DismissUrl;

#[derive(Route)]
#[route(POST "/ui/subscriptions/filter/{id}")]
struct FilterUrl {
    id: usize,
}

#[derive(Default, Signals)]
struct Subscriptions {
    search: String,
    command: String,
    saving: bool,
    paused: [bool; 3],
}

#[derive(Element)]
#[el(section, class = "ui-example max-w-2xl mx-auto")]
struct Directory<C: Html> {
    #[attr(signals)]
    #[default]
    signals: Subscriptions,
    #[el]
    body: C,
}

type Channel = Row<(
    Td<&'static str>,
    Td<Badge>,
    Td<Button<&'static str, On<ConfirmUrl>>>,
)>;

#[derive(Element)]
enum Results {
    Matches(Vec<Channel>),
    #[el(tr)]
    Empty(
        #[el(td, colspan = "3", class = "py-6 text-center text-bui-muted")]
        #[el(span, role = "status")]
        &'static str,
    ),
}

type Channels = DataTable<(Th, Th, Th), Results>;
type Change = Form<ChangeUrl, Confirmation<String, CancelUrl>>;
type Topic = CommandItem<&'static str, On<FilterUrl>>;
type Commands = CommandPanel<CommandGroup<Vec<Topic>>>;

impl Subscriptions {
    const TOPICS: [&'static str; 3] = ["Build results", "Release notes", "Weekly digest"];
    const CHANGE: Dialog<Modal<Change>, CancelUrl> =
        Dialog::new("change", "Change subscription", CancelUrl);
    const COMMANDS: Dialog<Commands, DismissUrl> =
        Dialog::new("commands", "Find a topic", DismissUrl);
    const CHANNELS: Target<Channels> = Target::new("channels");

    fn table(&self) -> Channels {
        let query = self.search.trim().to_lowercase();
        let rows = Self::TOPICS
            .into_iter()
            .enumerate()
            .filter(|(_, topic)| topic.to_lowercase().contains(&query))
            .map(|(id, topic)| {
                let paused = self.paused[id];
                let status = Badge {
                    variant: if paused {
                        BadgeVariant::Secondary
                    } else {
                        BadgeVariant::Success
                    },
                    ..Badge::new(if paused { "Paused" } else { "Active" })
                };
                let action = Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    ..Button::action(ConfirmUrl { id }, if paused { "Resume" } else { "Pause" })
                };
                Row((Td::new(topic), Td::new(status), Td::new(action)))
            })
            .collect::<Vec<_>>();
        let results = if rows.is_empty() {
            Results::Empty("No topics match your search.")
        } else {
            Results::Matches(rows)
        };
        DataTable {
            target: Some(Self::CHANNELS),
            label: Some("Subscriptions"),
            ..DataTable::new((Th("Topic"), Th("Delivery"), Th("Action")), results)
        }
    }
}

async fn page(view: View<AppLayout>) -> impl IntoResponse {
    let search = SearchField {
        placeholder: Some("Search topics"),
        ..SearchField::new("Search topics", Subscriptions::SEARCH, SearchUrl)
    };
    view.page(
        "Subscriptions",
        Directory::new((
            Card::new((
                CardHeader::new(
                    CardTitle("Subscriptions"),
                    Button::action(CommandsUrl, "Find a topic"),
                ),
                CardContent::new((search, Subscriptions::default().table())),
            )),
            Subscriptions::CHANGE,
            Subscriptions::COMMANDS,
        )),
    )
}

async fn search(Signal(settings): Signal<Subscriptions>) -> impl IntoResponse {
    PatchElements::new(settings.table())
}

async fn confirm(
    RouteParams(ConfirmUrl { id }): RouteParams<ConfirmUrl>,
    Signal(settings): Signal<Subscriptions>,
) -> Result<impl IntoResponse, StatusCode> {
    let topic = Subscriptions::TOPICS.get(id).ok_or(StatusCode::NOT_FOUND)?;
    let action = if settings.paused[id] {
        "Resume"
    } else {
        "Pause"
    };
    let prompt = Confirmation::new(format!("{action} emails for {topic}?"), CancelUrl, action);
    let form = Form {
        pending: Some(Subscriptions::SAVING),
        ..Form::new(
            ChangeUrl {
                id,
                paused: !settings.paused[id],
            },
            prompt,
        )
    };
    Ok(Subscriptions::CHANGE.patch(Some(Modal(form))))
}

async fn change(
    RouteParams(ChangeUrl {
        id,
        paused: desired,
    }): RouteParams<ChangeUrl>,
    Signal(settings): Signal<Subscriptions>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut paused = settings.paused;
    let value = paused.get_mut(id).ok_or(StatusCode::NOT_FOUND)?;
    *value = desired;
    let updated = Subscriptions { paused, ..settings };
    Ok(SseEvents((
        Subscriptions::CHANGE.patch(None),
        PatchSignals::new((Subscriptions::PAUSED, paused)),
        PatchElements::new(updated.table()),
    )))
}

async fn cancel() -> impl IntoResponse {
    Subscriptions::CHANGE.patch(None)
}

async fn commands() -> impl IntoResponse {
    let items = Subscriptions::TOPICS
        .into_iter()
        .enumerate()
        .map(|(id, label)| CommandItem::action(FilterUrl { id }, label))
        .collect();
    let panel = CommandPanel::new(
        Subscriptions::COMMAND,
        CommandGroup {
            heading: "Topics",
            items,
        },
    );
    SseEvents((
        PatchSignals::new((Subscriptions::COMMAND, "")),
        Subscriptions::COMMANDS.patch(Some(panel)),
    ))
}

async fn dismiss() -> impl IntoResponse {
    Subscriptions::COMMANDS.patch(None)
}

async fn filter(
    RouteParams(FilterUrl { id }): RouteParams<FilterUrl>,
    Signal(settings): Signal<Subscriptions>,
) -> Result<impl IntoResponse, StatusCode> {
    let topic = *Subscriptions::TOPICS.get(id).ok_or(StatusCode::NOT_FOUND)?;
    let filtered = Subscriptions {
        search: topic.to_owned(),
        ..settings
    };
    Ok(SseEvents((
        Subscriptions::COMMANDS.patch(None),
        PatchSignals::new((Subscriptions::SEARCH, topic)),
        PatchElements::new(filtered.table()),
    )))
}

pub(super) fn router() -> Router {
    Router::new()
        .merge(Endpoint::<SubscriptionsUrl>::router(page))
        .merge(Endpoint::<SearchUrl>::router(search))
        .merge(Endpoint::<ConfirmUrl>::router(confirm))
        .merge(Endpoint::<ChangeUrl>::router(change))
        .merge(Endpoint::<CancelUrl>::router(cancel))
        .merge(Endpoint::<CommandsUrl>::router(commands))
        .merge(Endpoint::<DismissUrl>::router(dismiss))
        .merge(Endpoint::<FilterUrl>::router(filter))
}
