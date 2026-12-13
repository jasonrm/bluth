//! Sorting and cursors travel in URLs, selection belongs to the page, and the
//! progress stream only patches progress. No request rewrites the other two.
use std::{fmt, str::FromStr, time::Duration};

use axum::{Router, http::StatusCode, response::IntoResponse};
use bluth::datastar::{
    ActionOptions, ActionRequest, AsyncSse, Deferred, KeyedTarget, LoadTrigger, PatchElements,
    PatchSignals, SignalFilter, SseSink, Target, attr, init, text,
};
use bluth::{Element, Endpoint, Html, Route, RouteParams, Signal, SignalExpr, Signals, View};
use bluth_ui::{
    BulkActions, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader, CardTitle,
    DataTable, Pager, Pending, Selection, Skeleton, SkeletonShape, SortDirection, SortHeader, Td,
    Th,
};

use crate::layout::AppLayout;

#[derive(Route)]
#[route(GET "/ui/jobs")]
pub(super) struct JobsUrl;

#[derive(Route)]
#[route(GET "/ui/jobs/progress")]
struct ProgressUrl;

#[derive(Clone, Copy, Route)]
#[route(GET "/ui/jobs/page/{order}/{number}")]
struct PageUrl {
    order: Order,
    number: usize,
}

#[derive(Route)]
#[route(POST "/ui/jobs/review/{reviewed}")]
struct ReviewUrl {
    reviewed: bool,
}

#[derive(Default, Signals)]
struct Jobs {
    selected: Vec<u32>,
    reviewed: Vec<u32>,
    reviewing: bool,
    progress: [u8; 8],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Name,
    NameDesc,
    Size,
    SizeDesc,
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Name => "name",
            Self::NameDesc => "name-desc",
            Self::Size => "size",
            Self::SizeDesc => "size-desc",
        })
    }
}

impl FromStr for Order {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "name" => Ok(Self::Name),
            "name-desc" => Ok(Self::NameDesc),
            "size" => Ok(Self::Size),
            "size-desc" => Ok(Self::SizeDesc),
            _ => Err("unknown ordering"),
        }
    }
}

#[derive(Clone, Copy)]
struct Job {
    id: u32,
    name: &'static str,
    size: u32,
}

impl Job {
    const ALL: [Self; 8] = [
        Self::new(1, "Accounts", 56),
        Self::new(2, "Billing", 21),
        Self::new(3, "Contacts", 72),
        Self::new(4, "Documents", 90),
        Self::new(5, "Events", 34),
        Self::new(6, "Invoices", 12),
        Self::new(7, "Orders", 56),
        Self::new(8, "Products", 48),
    ];

    const fn new(id: u32, name: &'static str, size: u32) -> Self {
        Self { id, name, size }
    }

    fn row(self) -> JobRow {
        JobRow {
            id: self.id,
            select: Td::new(Selection::new(Jobs::SELECTED, [self.id], self.name)),
            name: Td::new(JobTitle::new(self.name, self.id)),
            size: Td::new(self.size),
            progress: (),
        }
    }
}

#[derive(Element)]
#[el(tr, Results::ROW.at(*id))]
struct JobRow {
    #[data]
    id: u32,
    #[el]
    select: Td<Selection<u32>>,
    #[el]
    name: Td<JobTitle>,
    #[el]
    size: Td<u32>,
    #[el(td, class = "py-3 px-2 sm:px-4 font-bui-mono", text(Percent(*id)))]
    progress: (),
}

#[derive(Element)]
struct JobTitle {
    #[el]
    name: &'static str,
    #[data]
    id: u32,
    #[el(span, class = "block text-bui-xs text-bui-muted", text(Reviewed(*id)))]
    review: (),
}

struct Percent(u32);
impl SignalExpr for Percent {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}[{}] + '%'", Jobs::PROGRESS.name, self.0 - 1)
    }
}

struct Reviewed(u32);
impl SignalExpr for Reviewed {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "${}.includes({}) ? 'Reviewed' : 'Pending'",
            Jobs::REVIEWED.name,
            self.0
        )
    }
}

type Heading = SortHeader<ActionRequest<PageUrl>>;
type Headers = (Th<Selection<u32, Vec<u32>>>, Heading, Heading, Th);

#[derive(Element)]
#[el(div, Results::TARGET, class = "flex flex-col gap-3")]
struct Results {
    #[el]
    table: DataTable<Headers, Vec<JobRow>>,
    #[el]
    pager: Pager<ActionRequest<PageUrl>, String>,
}

impl Results {
    const TARGET: Target<Self> = Target::new("job-results");
    const ROW: KeyedTarget<u32, JobRow> = KeyedTarget::new("import-job-");
    const SIZE: usize = 3;
}

impl PageUrl {
    /// The URL fully specifies this view. Never send the selection or live
    /// progress arrays in a query string when navigating.
    fn request(self) -> ActionRequest<Self> {
        ActionRequest::new(
            self,
            ActionOptions {
                filter_signals: SignalFilter {
                    exclude: Some(".*"),
                    ..SignalFilter::default()
                },
                ..ActionOptions::default()
            },
        )
    }

    fn heading(self, label: &'static str, ascending: Order, descending: Order) -> Heading {
        let direction = if self.order == ascending {
            Some(SortDirection::Ascending)
        } else if self.order == descending {
            Some(SortDirection::Descending)
        } else {
            None
        };
        let order = if self.order == ascending {
            descending
        } else {
            ascending
        };
        SortHeader {
            direction,
            ..SortHeader::new(label, Self { order, number: 1 }.request())
        }
    }

    fn results(self) -> Result<Results, StatusCode> {
        let mut jobs = Job::ALL;
        let pages = jobs.len().div_ceil(Results::SIZE);
        if !(1..=pages).contains(&self.number) {
            return Err(StatusCode::NOT_FOUND);
        }
        match self.order {
            Order::Name | Order::NameDesc => jobs.sort_by_key(|job| (job.name, job.id)),
            Order::Size | Order::SizeDesc => jobs.sort_by_key(|job| (job.size, job.id)),
        }
        if matches!(self.order, Order::NameDesc | Order::SizeDesc) {
            jobs.reverse();
        }
        let start = (self.number - 1) * Results::SIZE;
        let visible = &jobs[start..(start + Results::SIZE).min(jobs.len())];
        let ids = visible.iter().map(|job| job.id).collect();
        let headers = (
            Th(Selection::new(Jobs::SELECTED, ids, "Select this page")),
            self.heading("Job", Order::Name, Order::NameDesc),
            self.heading("MB", Order::Size, Order::SizeDesc),
            Th("Progress"),
        );
        let table = DataTable {
            label: Some("Import jobs"),
            ..DataTable::new(headers, visible.iter().copied().map(Job::row).collect())
        };
        let pager = Pager::new(
            (self.number > 1).then(|| {
                Self {
                    number: self.number - 1,
                    ..self
                }
                .request()
            }),
            format!("Page {} of {pages}", self.number),
            (self.number < pages).then(|| {
                Self {
                    number: self.number + 1,
                    ..self
                }
                .request()
            }),
        );
        Ok(Results { table, pager })
    }
}

#[derive(Element)]
#[el(section, class = "ui-example max-w-3xl mx-auto", init(ProgressUrl))]
struct Workspace<C: Html> {
    #[attr(signals)]
    #[default]
    signals: Jobs,
    #[el]
    body: C,
}

// While review is in flight, keep the submitted selection stable. Live progress
// still updates the rows without replacing this fieldset.
#[derive(Element)]
#[el(fieldset, aria-label = "Job results", class = "m-0 min-w-0 p-0 [border:0]", attr("disabled", Jobs::REVIEWING))]
struct JobResults<C: Html>(C);

#[derive(Element)]
#[el(div, class = "flex flex-col gap-3")]
struct LoadingJobs {
    #[el(span, role = "status", class = "text-bui-xs text-bui-muted")]
    status: &'static str,
    #[el]
    rows: [Skeleton; Results::SIZE],
}

async fn page(view: View<AppLayout>) -> impl IntoResponse {
    let actions = BulkActions::new(
        Jobs::SELECTED,
        (
            Button {
                size: ButtonSize::Sm,
                pending: Some(Pending(Jobs::REVIEWING)),
                ..Button::action(ReviewUrl { reviewed: true }, "Mark reviewed")
            },
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                pending: Some(Pending(Jobs::REVIEWING)),
                ..Button::action(ReviewUrl { reviewed: false }, "Reopen")
            },
        ),
    );
    let results = Deferred {
        trigger: LoadTrigger::Visible,
        ..Deferred::new(
            Results::TARGET,
            PageUrl {
                order: Order::Name,
                number: 1,
            }
            .request(),
            LoadingJobs {
                status: "Loading jobs…",
                rows: [Skeleton {
                    shape: SkeletonShape::Block,
                    ..Skeleton::default()
                }; Results::SIZE],
            },
        )
    };
    view.page(
        "Import jobs",
        Workspace::new(Card::new((
            CardHeader::new(CardTitle("Import jobs"), actions),
            CardContent::new(JobResults(results)),
        ))),
    )
}

async fn results(RouteParams(url): RouteParams<PageUrl>) -> Result<impl IntoResponse, StatusCode> {
    Ok(PatchElements::new(url.results()?))
}

async fn review(
    RouteParams(ReviewUrl { reviewed }): RouteParams<ReviewUrl>,
    Signal(jobs): Signal<Jobs>,
) -> impl IntoResponse {
    let ids = Job::ALL
        .into_iter()
        .filter(|job| {
            if jobs.selected.contains(&job.id) {
                reviewed
            } else {
                jobs.reviewed.contains(&job.id)
            }
        })
        .map(|job| job.id)
        .collect::<Vec<_>>();
    PatchSignals::new(((Jobs::REVIEWED, ids), (Jobs::SELECTED, Vec::new())))
}

async fn progress() -> impl IntoResponse {
    AsyncSse::new(async |sink: SseSink| {
        for step in 1..=20 {
            tokio::time::sleep(Duration::from_millis(750)).await;
            let values = Job::ALL.map(|job| (step * (5 + job.id % 5)).min(100) as u8);
            sink.send(PatchSignals::new((Jobs::PROGRESS, values)))
                .await?;
        }
        Ok(())
    })
}

pub(super) fn router() -> Router {
    Router::new()
        .merge(Endpoint::<JobsUrl>::router(page))
        .merge(Endpoint::<PageUrl>::router(results))
        .merge(Endpoint::<ReviewUrl>::router(review))
        .merge(Endpoint::<ProgressUrl>::router(progress))
}
