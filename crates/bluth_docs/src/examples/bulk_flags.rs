use axum::response::IntoResponse;
use bluth::datastar::{
    Event, InitialSignals, On, PatchElements, PatchMode, PatchSignals, SetAll, SignalFilter,
    SseEvent, SseEvents, Target, ToggleAll, attr as ds_attr, bind, class_when, computed,
    indicator, text,
};
use bluth::{ComputedKey, Element, RawExpr, Route, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

pub const FLAG_SELECTED_COUNT: ComputedKey<u32> = ComputedKey::new("flagSelectedCount");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/bulk-flags")]
pub struct BulkFlagsPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(PATCH "/examples/bulk-flags/enable")]
pub struct BulkFlagsEnableUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(PATCH "/examples/bulk-flags/disable")]
pub struct BulkFlagsDisableUrl;

pub const FLAG_TABLE_BODY: Target<FlagRows> = Target::new("ex-flag-rows");

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct FlagConsoleSignals {
    pub flag_sel_sse: bool,
    pub flag_sel_morph: bool,
    pub flag_sel_brotli: bool,
    pub flag_sel_audit: bool,
    pub flag_on_sse: bool,
    pub flag_on_morph: bool,
    pub flag_on_brotli: bool,
    pub flag_on_audit: bool,
    pub flag_busy: bool,
    pub flag_notice: String,
}

impl Default for FlagConsoleSignals {
    fn default() -> Self {
        Self {
            flag_sel_sse: false,
            flag_sel_morph: false,
            flag_sel_brotli: false,
            flag_sel_audit: false,
            flag_on_sse: true,
            flag_on_morph: true,
            flag_on_brotli: false,
            flag_on_audit: false,
            flag_busy: false,
            flag_notice: "Select flags and apply a bulk @patch.".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct FlagSpec {
    name: &'static str,
    description: &'static str,
    sel: bluth::SignalKey<bool>,
}

const FLAG_SPECS: [FlagSpec; 4] = [
    FlagSpec {
        name: "streaming_sse",
        description: "Chunked AsyncSse event streaming",
        sel: FlagConsoleSignals::FLAG_SEL_SSE,
    },
    FlagSpec {
        name: "view_transition_morph",
        description: "Scoped View Transitions on DOM morphs",
        sel: FlagConsoleSignals::FLAG_SEL_MORPH,
    },
    FlagSpec {
        name: "brotli_assets",
        description: "Pre-compressed static asset bundles",
        sel: FlagConsoleSignals::FLAG_SEL_BROTLI,
    },
    FlagSpec {
        name: "signal_audit_log",
        description: "Filtered client-side signal telemetry",
        sel: FlagConsoleSignals::FLAG_SEL_AUDIT,
    },
];

#[derive(Element)]
#[el(tr, class = "border-t border-gray-800 transition-colors")]
pub struct FlagRow {
    #[attr]
    pub highlight: bluth::attr::DynAttr<
        bluth::attr::PrefixedName,
        bluth::signal::ExprDisplay<bluth::SignalKey<bool>>,
    >,
    #[el(td, class = "py-2.5 pr-3")]
    pub checkbox: FlagCheckbox,
    #[el(td, class = "py-2.5 pr-4 font-mono text-sm text-white")]
    pub name: &'static str,
    #[el(td, class = "py-2.5 pr-4 text-sm text-gray-400")]
    pub description: &'static str,
    #[el(td, class = "py-2.5 text-right")]
    pub badge: FlagBadge,
}

#[derive(Element)]
#[el(input, type = "checkbox", class = "rounded bg-gray-800")]
pub struct FlagCheckbox {
    #[attr]
    pub bind_attr: bluth::datastar::Bind<bool>,
}

#[derive(Element)]
pub enum FlagBadge {
    #[el(span, class = "inline-block w-20 text-center rounded-full bg-green-900/70 py-0.5 text-xs font-medium text-green-300")]
    Enabled(&'static str),
    #[el(span, class = "inline-block w-20 text-center rounded-full bg-gray-800 py-0.5 text-xs font-medium text-gray-400")]
    Disabled(&'static str),
}

#[derive(Element)]
pub struct FlagRows {
    #[el]
    pub rows: Vec<FlagRow>,
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-4",
    computed(
        FLAG_SELECTED_COUNT,
        RawExpr("($flagSelSse?1:0)+($flagSelMorph?1:0)+($flagSelBrotli?1:0)+($flagSelAudit?1:0)")
    )
)]
pub struct FlagConsole {
    #[attr]
    #[default(InitialSignals {
        only_if_missing: true,
        ..InitialSignals::new(FlagConsoleSignals::default())
    })]
    pub signals: InitialSignals<FlagConsoleSignals>,
    #[el(div, class = "flex flex-wrap gap-2 items-center justify-between")]
    #[default(FlagToolbar::new())]
    pub toolbar: FlagToolbar,
    #[el(div, class = "overflow-x-auto rounded border border-gray-800 bg-gray-950/60 px-3")]
    pub table: FlagTable,
    #[el(p, class = "min-h-5 text-xs text-cyan-300", text(FlagConsoleSignals::FLAG_NOTICE))]
    pub notice: (),
}

#[derive(Element)]
pub struct FlagToolbar {
    #[el(div, class = "flex flex-wrap gap-2")]
    #[default(FlagSelectionButtons::new())]
    pub selection: FlagSelectionButtons,
    #[el(div, class = "flex flex-wrap gap-2 items-center")]
    #[default(FlagBulkActions::new())]
    pub actions: FlagBulkActions,
}

#[derive(Element)]
pub struct FlagSelectionButtons {
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-800 hover:bg-gray-700 px-2.5 py-1 text-xs text-gray-200",
        On::new(
            Event::Click,
            SetAll {
                value: true,
                filter: SignalFilter {
                    include: Some("^flagSel"),
                    exclude: None,
                },
            }
        )
    )]
    #[default("Select All")]
    pub all: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-800 hover:bg-gray-700 px-2.5 py-1 text-xs text-gray-200",
        On::new(
            Event::Click,
            SetAll {
                value: false,
                filter: SignalFilter {
                    include: Some("^flagSel"),
                    exclude: None,
                },
            }
        )
    )]
    #[default("Clear")]
    pub none: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-800 hover:bg-gray-700 px-2.5 py-1 text-xs text-gray-200",
        On::new(
            Event::Click,
            ToggleAll {
                filter: SignalFilter {
                    include: Some("^flagSel"),
                    exclude: None,
                },
            }
        )
    )]
    #[default("Invert")]
    pub invert: &'static str,
}

#[derive(Element)]
pub struct FlagBulkActions {
    #[el(
        span,
        class = "w-20 text-right text-xs text-gray-400 tabular-nums",
        text(RawExpr("$flagSelectedCount + ' selected'"))
    )]
    pub count: (),
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 hover:bg-green-600 disabled:opacity-40 px-3 py-1 text-xs text-white",
        indicator(FlagConsoleSignals::FLAG_BUSY),
        ds_attr("disabled", RawExpr("$flagBusy || $flagSelectedCount === 0")),
        On::new(Event::Click, BulkFlagsEnableUrl)
    )]
    #[default("Enable Selected")]
    pub enable: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-amber-700 hover:bg-amber-600 disabled:opacity-40 px-3 py-1 text-xs text-white",
        indicator(FlagConsoleSignals::FLAG_BUSY),
        ds_attr("disabled", RawExpr("$flagBusy || $flagSelectedCount === 0")),
        On::new(Event::Click, BulkFlagsDisableUrl)
    )]
    #[default("Disable Selected")]
    pub disable: &'static str,
}

#[derive(Element)]
#[el(table, class = "w-full text-left")]
pub struct FlagTable {
    #[el(thead, class = "text-xs uppercase text-gray-400")]
    #[el(tr)]
    #[default(FlagTableHeader::new())]
    pub head: FlagTableHeader,
    #[el(tbody, FLAG_TABLE_BODY)]
    pub body: FlagRows,
}

#[derive(Element)]
pub struct FlagTableHeader {
    #[el(th, class = "py-2 pr-3 w-8")]
    #[default("Sel")]
    pub sel: &'static str,
    #[el(th, class = "py-2 pr-4")]
    #[default("Flag")]
    pub flag: &'static str,
    #[el(th, class = "py-2 pr-4")]
    #[default("Description")]
    pub desc: &'static str,
    #[el(th, class = "py-2 text-right")]
    #[default("Status")]
    pub status: &'static str,
}

const SOURCE: &str = r#"// Select/invert rows with @setAll and @toggleAll filtered by regex:
On::new(Event::Click, ToggleAll {
    filter: SignalFilter { include: Some("^flagSel"), exclude: None },
})

// Disable bulk buttons when computed selection count is zero:
computed(FLAG_SELECTED_COUNT, RawExpr("($flagSelSse?1:0)+..."))
ds::attr("disabled", RawExpr("$flagBusy || $flagSelectedCount === 0"))

// PATCH updates selected flags, patches tbody inner HTML, and clears selection signals:
SseEvents((PatchElements { mode: PatchMode::Inner, ..PatchElements::at(FLAG_TABLE_BODY, rows) }, PatchSignals::new(updated)))"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-computed",
    "data-text",
    "data-class",
    "data-attr",
    "data-indicator",
    "data-on",
];

pub struct BulkFlags;

impl BulkFlags {
    pub fn rows(signals: &FlagConsoleSignals) -> FlagRows {
        let states = [
            signals.flag_on_sse,
            signals.flag_on_morph,
            signals.flag_on_brotli,
            signals.flag_on_audit,
        ];
        let rows = FLAG_SPECS
            .into_iter()
            .zip(states)
            .map(|(spec, enabled)| FlagRow {
                highlight: class_when("bg-gray-800", spec.sel),
                checkbox: FlagCheckbox {
                    bind_attr: bind(spec.sel),
                },
                name: spec.name,
                description: spec.description,
                badge: if enabled {
                    FlagBadge::Enabled("Enabled")
                } else {
                    FlagBadge::Disabled("Disabled")
                },
            })
            .collect();
        FlagRows { rows }
    }

    pub fn page() -> ExamplePage<FlagConsole> {
        let initial = FlagConsoleSignals::default();
        ExamplePage::new(
            "Feature Flag Console",
            "Select rows individually or with @setAll / @toggleAll, track the selection count via data-computed, and bulk-enable or disable flags with a single @patch SSE response.",
            ATTRIBUTES,
            FlagConsole::new(FlagTable::new(Self::rows(&initial))),
            SOURCE,
            Some((super::inline_card::InlineCardPageUrl.path(), "Inline Webhook Editor")),
            Some((
                super::inventory_table::InventoryTablePageUrl.path(),
                "Editable Rack Inventory",
            )),
        )
    }

    pub fn apply(mut signals: FlagConsoleSignals, target: bool) -> SseEvents<impl SseEvent + use<>> {
        let mut changed = 0usize;
        if signals.flag_sel_sse {
            signals.flag_on_sse = target;
            signals.flag_sel_sse = false;
            changed += 1;
        }
        if signals.flag_sel_morph {
            signals.flag_on_morph = target;
            signals.flag_sel_morph = false;
            changed += 1;
        }
        if signals.flag_sel_brotli {
            signals.flag_on_brotli = target;
            signals.flag_sel_brotli = false;
            changed += 1;
        }
        if signals.flag_sel_audit {
            signals.flag_on_audit = target;
            signals.flag_sel_audit = false;
            changed += 1;
        }
        let verb = if target { "Enabled" } else { "Disabled" };
        signals.flag_notice = format!("{verb} {changed} flag(s).");
        signals.flag_busy = false;

        let rows = Self::rows(&signals);
        let elements = PatchElements {
            mode: PatchMode::Inner,
            ..PatchElements::at(FLAG_TABLE_BODY, rows)
        };
        let patch_signals = PatchSignals::new(bluth::SignalJson(signals));
        SseEvents((elements, patch_signals))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Feature Flag Console", Self::page())
    }

    pub async fn enable(Signal(signals): Signal<FlagConsoleSignals>) -> impl IntoResponse {
        Self::apply(signals, true)
    }

    pub async fn disable(Signal(signals): Signal<FlagConsoleSignals>) -> impl IntoResponse {
        Self::apply(signals, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn bulk_flags_page_renders_ifmissing_computed_and_bulk_actions() {
        let html = BulkFlags::page().to_string();
        assert!(html.contains("data-signals__ifmissing="));
        assert!(html.contains("data-computed:flag-selected-count="));
        assert!(html.contains(r#"data-bind="flagSelSse""#));
        assert!(html.contains(r#"data-class:bg-gray-800="$flagSelSse""#));
        assert!(html.contains(r#"@setAll(true, {include: /^flagSel/})"#));
        assert!(html.contains(r#"@toggleAll({include: /^flagSel/})"#));
        assert!(html.contains(r#"data-on:click="@patch('/examples/bulk-flags/enable')""#));
    }

    #[test]
    fn bulk_apply_updates_selected_flags_and_clears_selection() {
        let signals = FlagConsoleSignals {
            flag_sel_brotli: true,
            flag_sel_audit: true,
            ..FlagConsoleSignals::default()
        };
        let transcript: SseTranscript = BulkFlags::apply(signals, true)
            .to_string()
            .parse()
            .expect("transcript");
        assert!(transcript.signal(FlagConsoleSignals::FLAG_ON_BROTLI).expect("brotli"));
        assert!(transcript.signal(FlagConsoleSignals::FLAG_ON_AUDIT).expect("audit"));
        assert!(!transcript.signal(FlagConsoleSignals::FLAG_SEL_BROTLI).expect("cleared"));
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#ex-flag-rows"));
        assert_eq!(patch.mode, PatchMode::Inner);
    }
}
