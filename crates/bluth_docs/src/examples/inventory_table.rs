use axum::response::IntoResponse;
use bluth::datastar::{
    Event, KeyedTarget, On, PatchElements, PatchMode, PatchSignals, RemoveElements, SseEvent,
    SseEvents, Target, attr as ds_attr, bind, indicator,
};
use bluth::{Element, RawExpr, Route, RouteParams, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/inventory-table")]
pub struct InventoryTablePageUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/examples/inventory-table/rows/{row_id}/edit")]
pub struct RackRowEditUrl {
    pub row_id: u32,
    #[query]
    pub hostname: Option<String>,
    #[query]
    pub role: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/examples/inventory-table/rows/{row_id}/cancel")]
pub struct RackRowCancelUrl {
    pub row_id: u32,
    #[query]
    pub hostname: Option<String>,
    #[query]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(PUT "/examples/inventory-table/rows/{row_id}")]
pub struct RackRowSaveUrl {
    pub row_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(DELETE "/examples/inventory-table/rows/{row_id}")]
pub struct RackRowDeleteUrl {
    pub row_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/inventory-table/reset")]
pub struct RackResetUrl;

pub const RACK_TBODY: Target<RackRows> = Target::new("ex-rack-rows");
pub const RACK_ROW: KeyedTarget<u32, RackRow> = KeyedTarget::new("ex-rack-row-");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RackNode {
    pub id: u32,
    pub hostname: String,
    pub role: String,
}

const DEFAULT_NODES: [(u32, &str, &str); 4] = [
    (1, "edge-iad-01", "Ingress Proxy"),
    (2, "api-iad-04", "Axum Worker"),
    (3, "db-iad-02", "Primary Replica"),
    (4, "cache-iad-03", "Session Store"),
];

#[derive(Debug, Default, Clone, PartialEq, Eq, Signals)]
pub struct RackSignals {
    pub rack_editing: u32,
    pub rack_hostname: String,
    pub rack_role: String,
    pub rack_busy: bool,
}

#[derive(Element)]
pub enum RackRow {
    Display(RackDisplayRow),
    Editing(RackEditRow),
}

#[derive(Element)]
#[el(tr, RACK_ROW.at(*row_id), class = "h-12 border-t border-gray-800")]
pub struct RackDisplayRow {
    #[data]
    pub row_id: u32,
    #[el(td, class = "py-1.5 pr-3")]
    #[el(
        span,
        class = "block h-8 leading-8 px-2.5 rounded border border-transparent font-mono text-sm text-white truncate"
    )]
    pub hostname: String,
    #[el(td, class = "py-1.5 pr-3")]
    #[el(
        span,
        class = "block h-8 leading-8 px-2.5 rounded border border-transparent text-sm text-gray-300 truncate"
    )]
    pub role: String,
    #[el(td, class = "py-1.5 text-right whitespace-nowrap space-x-2")]
    pub actions: RackRowActions,
}

#[derive(Element)]
pub struct RackRowActions {
    #[data]
    pub row_id: u32,
    #[data]
    pub edit_url: RackRowEditUrl,
    #[el(
        button,
        type = "button",
        class = "w-16 h-8 rounded bg-gray-800 hover:bg-gray-700 disabled:opacity-40 text-xs text-white",
        indicator(RackSignals::RACK_BUSY),
        ds_attr("disabled", RawExpr("$rackBusy || $rackEditing !== 0")),
        On::new(Event::Click, edit_url.clone())
    )]
    #[default("Edit")]
    pub edit: &'static str,
    #[el(
        button,
        type = "button",
        class = "w-16 h-8 rounded bg-rose-900/70 hover:bg-rose-800 disabled:opacity-40 text-xs text-rose-200",
        indicator(RackSignals::RACK_BUSY),
        ds_attr("disabled", RawExpr("$rackBusy || $rackEditing !== 0")),
        On::new(Event::Click, RackRowDeleteUrl::new(*row_id))
    )]
    #[default("Remove")]
    pub remove: &'static str,
}

#[derive(Element)]
#[el(
    tr,
    RACK_ROW.at(*row_id),
    class = "h-12 border-t border-gray-800 bg-gray-800/50",
    On {
        window: true,
        ..On::new(
            Event::Keydown,
            RawExpr(format!("evt.key === 'Escape' && @get('{cancel_url}')"))
        )
    },
    On::new(
        Event::Keydown,
        RawExpr(format!(
            "evt.key === 'Enter' && evt.target.tagName === 'INPUT' && @put('{}')",
            RackRowSaveUrl::new(*row_id)
        ))
    )
)]
pub struct RackEditRow {
    #[data]
    pub row_id: u32,
    #[data]
    pub cancel_url: RackRowCancelUrl,
    #[el(td, class = "py-1.5 pr-3")]
    #[el(
        input,
        type = "text",
        class = "w-full h-8 rounded border border-gray-700 bg-gray-900 px-2.5 font-mono text-sm text-white",
        bind(RackSignals::RACK_HOSTNAME)
    )]
    pub hostname_input: (),
    #[el(td, class = "py-1.5 pr-3")]
    #[el(
        input,
        type = "text",
        class = "w-full h-8 rounded border border-gray-700 bg-gray-900 px-2.5 text-sm text-white",
        bind(RackSignals::RACK_ROLE)
    )]
    pub role_input: (),
    #[el(td, class = "py-1.5 text-right whitespace-nowrap space-x-2")]
    pub actions: RackEditActions,
}

#[derive(Element)]
pub struct RackEditActions {
    #[data]
    pub row_id: u32,
    #[data]
    pub cancel_url: RackRowCancelUrl,
    #[el(
        button,
        type = "button",
        class = "w-16 h-8 rounded bg-green-700 hover:bg-green-600 text-xs text-white",
        indicator(RackSignals::RACK_BUSY),
        ds_attr("disabled", RackSignals::RACK_BUSY),
        On::new(Event::Click, RackRowSaveUrl::new(*row_id))
    )]
    #[default("Save")]
    pub save: &'static str,
    #[el(
        button,
        type = "button",
        class = "w-16 h-8 rounded bg-gray-700 hover:bg-gray-600 disabled:opacity-40 text-xs text-white",
        ds_attr("disabled", RackSignals::RACK_BUSY),
        On::new(Event::Click, cancel_url.clone())
    )]
    #[default("Cancel")]
    pub cancel: &'static str,
}

#[derive(Element)]
pub struct RackRows {
    #[el]
    pub rows: Vec<RackRow>,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct RackInventory {
    #[attr(signals)]
    #[default(RackSignals::default())]
    pub signals: RackSignals,
    #[el(div, class = "flex items-center justify-between gap-2 min-h-8 text-xs text-gray-400")]
    #[default(RackHeaderBar::new())]
    pub bar: RackHeaderBar,
    #[el(div, class = "min-h-60 overflow-x-auto rounded border border-gray-800 bg-gray-950/60 px-3")]
    pub table: RackTable,
}

#[derive(Element)]
pub struct RackHeaderBar {
    #[el(span)]
    #[default("Click Edit to morph one row in-place (Esc cancels), or Remove to delete via SSE.")]
    pub hint: &'static str,
    #[el(
        button,
        type = "button",
        class = "shrink-0 rounded bg-gray-800 hover:bg-gray-700 px-2.5 py-1 text-xs text-gray-200",
        On::new(Event::Click, RackResetUrl)
    )]
    #[default("Restore All Rows")]
    pub reset: &'static str,
}

#[derive(Element)]
#[el(table, class = "w-full table-fixed text-left")]
pub struct RackTable {
    #[el(thead, class = "text-xs uppercase text-gray-400")]
    #[el(tr)]
    #[default(RackTableHead::new())]
    pub head: RackTableHead,
    #[el(tbody, RACK_TBODY)]
    pub body: RackRows,
}

#[derive(Element)]
pub struct RackTableHead {
    #[el(th, class = "py-2 pr-3 w-2/5")]
    #[default("Hostname")]
    pub host: &'static str,
    #[el(th, class = "py-2 pr-3 w-2/5")]
    #[default("Role")]
    pub role: &'static str,
    #[el(th, class = "py-2 text-right w-36")]
    #[default("Actions")]
    pub actions: &'static str,
}

const SOURCE: &str = r#"pub const RACK_ROW: KeyedTarget<u32, RackRow> = KeyedTarget::new("ex-rack-row-");

// Morph a single keyed row into edit mode while locking sibling row buttons:
PatchElements::at(RACK_ROW.at(row_id), RackRow::Editing(RackEditRow::new(row_id, ...)))

// Remove a keyed row with a View Transition:
RemoveElements { view_transition: true, ..RemoveElements::new(RACK_ROW.at(row_id)) }"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-indicator",
    "data-attr",
    "data-on",
];

pub struct InventoryTable;

impl InventoryTable {
    fn default_node(row_id: u32) -> RackNode {
        DEFAULT_NODES
            .iter()
            .find(|(id, _, _)| *id == row_id)
            .map(|(id, host, role)| RackNode {
                id: *id,
                hostname: (*host).to_owned(),
                role: (*role).to_owned(),
            })
            .unwrap_or_else(|| RackNode {
                id: row_id,
                hostname: format!("node-{row_id}"),
                role: "Worker".to_owned(),
            })
    }

    pub fn display_row(node: RackNode) -> RackRow {
        let edit_url = RackRowEditUrl {
            row_id: node.id,
            hostname: Some(node.hostname.clone()),
            role: Some(node.role.clone()),
        };
        RackRow::Display(RackDisplayRow {
            row_id: node.id,
            hostname: node.hostname,
            role: node.role,
            actions: RackRowActions::new(node.id, edit_url),
        })
    }

    pub fn default_rows() -> RackRows {
        RackRows {
            rows: DEFAULT_NODES
                .iter()
                .map(|(id, host, role)| {
                    Self::display_row(RackNode {
                        id: *id,
                        hostname: (*host).to_owned(),
                        role: (*role).to_owned(),
                    })
                })
                .collect(),
        }
    }

    pub fn page() -> ExamplePage<RackInventory> {
        ExamplePage::new(
            "Editable Rack Inventory",
            "Combines Edit Row and Delete Row patterns using KeyedTarget<u32, RackRow>. Editing locks sibling rows via data-attr:disabled, Escape cancels via data-on:keydown, and Remove sends RemoveElements.",
            ATTRIBUTES,
            RackInventory::new(RackTable::new(Self::default_rows())),
            SOURCE,
            Some((super::bulk_flags::BulkFlagsPageUrl.path(), "Feature Flag Console")),
            Some((
                super::signup_check::SignupCheckPageUrl.path(),
                "Live Handle & Password Signup",
            )),
        )
    }

    pub fn edit_reply(
        row_id: u32,
        hostname: Option<String>,
        role: Option<String>,
    ) -> SseEvents<impl SseEvent + use<>> {
        let fallback = Self::default_node(row_id);
        let node = RackNode {
            id: row_id,
            hostname: hostname.unwrap_or(fallback.hostname),
            role: role.unwrap_or(fallback.role),
        };
        let cancel_url = RackRowCancelUrl {
            row_id,
            hostname: Some(node.hostname.clone()),
            role: Some(node.role.clone()),
        };
        let row = RackRow::Editing(RackEditRow::new(
            row_id,
            cancel_url.clone(),
            RackEditActions::new(row_id, cancel_url),
        ));
        let patch = PatchElements {
            mode: PatchMode::Replace,
            ..PatchElements::at(RACK_ROW.at(row_id), row)
        };
        let signals = PatchSignals::new((
            (RackSignals::RACK_EDITING, row_id),
            (RackSignals::RACK_HOSTNAME, node.hostname),
            (RackSignals::RACK_ROLE, node.role),
            (RackSignals::RACK_BUSY, false),
        ));
        SseEvents((patch, signals))
    }

    pub fn save_reply(
        row_id: u32,
        hostname: String,
        role: String,
    ) -> SseEvents<impl SseEvent + use<>> {
        let fallback = Self::default_node(row_id);
        let node = RackNode {
            id: row_id,
            hostname: if hostname.trim().is_empty() {
                fallback.hostname
            } else {
                hostname
            },
            role: if role.trim().is_empty() {
                fallback.role
            } else {
                role
            },
        };
        let patch = PatchElements {
            mode: PatchMode::Replace,
            ..PatchElements::at(RACK_ROW.at(row_id), Self::display_row(node))
        };
        let signals = PatchSignals::new((
            (RackSignals::RACK_EDITING, 0_u32),
            (RackSignals::RACK_BUSY, false),
        ));
        SseEvents((patch, signals))
    }

    pub fn cancel_reply(
        row_id: u32,
        hostname: Option<String>,
        role: Option<String>,
    ) -> SseEvents<impl SseEvent + use<>> {
        let fallback = Self::default_node(row_id);
        let node = RackNode {
            id: row_id,
            hostname: hostname.unwrap_or(fallback.hostname),
            role: role.unwrap_or(fallback.role),
        };
        let patch = PatchElements {
            mode: PatchMode::Replace,
            ..PatchElements::at(RACK_ROW.at(row_id), Self::display_row(node))
        };
        let signals = PatchSignals::new((
            (RackSignals::RACK_EDITING, 0_u32),
            (RackSignals::RACK_BUSY, false),
        ));
        SseEvents((patch, signals))
    }

    pub fn delete_reply(row_id: u32) -> SseEvents<impl SseEvent + use<>> {
        let remove = RemoveElements {
            view_transition: true,
            ..RemoveElements::new(RACK_ROW.at(row_id))
        };
        let clear_busy = PatchSignals::new((RackSignals::RACK_BUSY, false));
        SseEvents((remove, clear_busy))
    }

    pub fn reset_reply() -> SseEvents<impl SseEvent + use<>> {
        let patch = PatchElements {
            mode: PatchMode::Inner,
            ..PatchElements::at(RACK_TBODY, Self::default_rows())
        };
        let signals = PatchSignals::new((
            (RackSignals::RACK_EDITING, 0_u32),
            (RackSignals::RACK_BUSY, false),
        ));
        SseEvents((patch, signals))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Editable Rack Inventory", Self::page())
    }

    pub async fn edit(
        RouteParams(RackRowEditUrl {
            row_id,
            hostname,
            role,
        }): RouteParams<RackRowEditUrl>,
    ) -> impl IntoResponse {
        Self::edit_reply(row_id, hostname, role)
    }

    pub async fn save(
        RouteParams(RackRowSaveUrl { row_id }): RouteParams<RackRowSaveUrl>,
        Signal(RackSignals {
            rack_hostname,
            rack_role,
            ..
        }): Signal<RackSignals>,
    ) -> impl IntoResponse {
        Self::save_reply(row_id, rack_hostname, rack_role)
    }

    pub async fn cancel(
        RouteParams(RackRowCancelUrl {
            row_id,
            hostname,
            role,
        }): RouteParams<RackRowCancelUrl>,
    ) -> impl IntoResponse {
        Self::cancel_reply(row_id, hostname, role)
    }

    pub async fn delete(
        RouteParams(RackRowDeleteUrl { row_id }): RouteParams<RackRowDeleteUrl>,
    ) -> impl IntoResponse {
        Self::delete_reply(row_id)
    }

    pub async fn reset() -> impl IntoResponse {
        Self::reset_reply()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn inventory_table_renders_keyed_rows_and_delete_routes() {
        let html = InventoryTable::page().to_string();
        assert!(html.contains(r#"id="ex-rack-row-1""#));
        assert!(html.contains("@get('/examples/inventory-table/rows/1/edit?"));
        assert!(html.contains(r#"@delete('/examples/inventory-table/rows/1')"#));
        assert!(html.contains(r#"data-attr:disabled="$rackBusy || $rackEditing !== 0""#));
    }

    #[test]
    fn edit_and_delete_replies_target_keyed_rows() {
        let edit: SseTranscript = InventoryTable::edit_reply(2, None, None)
            .to_string()
            .parse()
            .expect("edit");
        assert_eq!(edit.signal(RackSignals::RACK_EDITING).expect("editing"), 2);
        assert_eq!(edit.patches()[0].selector.as_deref(), Some("#ex-rack-row-2"));
        assert!(edit.patches()[0].elements.contains("data-on:keydown__window="));

        let removed: SseTranscript = InventoryTable::delete_reply(2)
            .to_string()
            .parse()
            .expect("delete");
        assert_eq!(removed.patches()[0].selector.as_deref(), Some("#ex-rack-row-2"));
        assert_eq!(removed.patches()[0].mode, PatchMode::Remove);
        assert!(removed.patches()[0].view_transition);
        assert!(!removed.signal(RackSignals::RACK_BUSY).expect("busy cleared"));
    }
}
