use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    Event, JsonSignals, On, OnSignalPatch, OnSignalPatchFilter, Peek, SignalFilter, bind, computed,
    effect, text,
};
use bluth::{ComputedKey, Element, RawExpr, Route, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

pub const PLAN_MONTHLY: ComputedKey<u32> = ComputedKey::new("planMonthly");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/signal-audit")]
pub struct SignalAuditPageUrl;

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct PlanAuditSignals {
    pub plan_tier: String,
    pub plan_seats: u32,
    pub plan_notes: String,
    pub audit_hits: u32,
    pub audit_summary: String,
    pub audit_snapshot_tick: u32,
    pub audit_last_log: String,
}

impl Default for PlanAuditSignals {
    fn default() -> Self {
        Self {
            plan_tier: "pro".to_owned(),
            plan_seats: 5,
            plan_notes: "Ignored by patch filter".to_owned(),
            audit_hits: 0,
            audit_summary: String::new(),
            audit_snapshot_tick: 1,
            audit_last_log: "Edit Plan Tier or Seats to trigger data-on-signal-patch.".to_owned(),
        }
    }
}

#[derive(Element)]
#[el(
    div,
    class = "space-y-4",
    computed(
        PLAN_MONTHLY,
        RawExpr("($planTier === 'enterprise' ? 49 : $planTier === 'pro' ? 19 : 9) * Number($planSeats)")
    ),
    OnSignalPatchFilter::new(SignalFilter {
        include: Some("^plan(Tier|Seats)$"),
        exclude: None,
    }),
    OnSignalPatch {
        debounce: Some(Duration::from_millis(120)),
        ..OnSignalPatch::new(RawExpr(
            "$auditHits++; $auditLastLog = 'Patch #' + $auditHits + ': ' + JSON.stringify(patch)"
        ))
    },
    effect(RawExpr(
        "$auditSummary = $planTier.toUpperCase() + ' × ' + $planSeats + ' seats = $' + $planMonthly + '/mo'"
    ))
)]
pub struct PlanAuditPlayground {
    #[attr(signals)]
    #[default(PlanAuditSignals::default())]
    pub signals: PlanAuditSignals,
    #[el(div, class = "grid sm:grid-cols-3 gap-3")]
    #[default(PlanInputs::new())]
    pub inputs: PlanInputs,
    #[el(div, class = "grid sm:grid-cols-2 gap-3 text-sm")]
    #[default(AuditReadouts::new())]
    pub readouts: AuditReadouts,
    #[el(div, class = "flex flex-wrap gap-3 items-center justify-between rounded bg-gray-800/70 p-3 text-xs")]
    #[default(PeekComparison::new())]
    pub peek: PeekComparison,
    #[el(div, class = "space-y-1")]
    #[default(FilteredJsonBox::new())]
    pub inspector: FilteredJsonBox,
}

#[derive(Element)]
pub struct PlanInputs {
    #[el(label, class = "block text-xs space-y-1")]
    #[default(PlanTierSelect::new())]
    pub tier: PlanTierSelect,
    #[el(label, class = "block text-xs space-y-1")]
    #[default(PlanSeatsInput::new())]
    pub seats: PlanSeatsInput,
    #[el(label, class = "block text-xs space-y-1")]
    #[default(PlanNotesInput::new())]
    pub notes: PlanNotesInput,
}

#[derive(Element)]
pub struct PlanTierSelect {
    #[el(span, class = "text-gray-400")]
    #[default("Plan Tier (watched)")]
    pub label: &'static str,
    #[el(
        select,
        class = "w-full rounded bg-gray-800 px-3 py-1.5 text-white",
        bind(PlanAuditSignals::PLAN_TIER)
    )]
    #[default(PlanTierOptions::new())]
    pub select: PlanTierOptions,
}

#[derive(Element)]
pub struct PlanTierOptions {
    #[el(option, value = "starter")]
    #[default("Starter ($9/seat)")]
    pub starter: &'static str,
    #[el(option, value = "pro")]
    #[default("Pro ($19/seat)")]
    pub pro: &'static str,
    #[el(option, value = "enterprise")]
    #[default("Enterprise ($49/seat)")]
    pub enterprise: &'static str,
}

#[derive(Element)]
pub struct PlanSeatsInput {
    #[el(span, class = "text-gray-400")]
    #[default("Seats (watched)")]
    pub label: &'static str,
    #[el(
        input,
        type = "number",
        min = "1",
        max = "250",
        class = "w-full rounded bg-gray-800 px-3 py-1.5 text-white",
        bind(PlanAuditSignals::PLAN_SEATS)
    )]
    pub input: (),
}

#[derive(Element)]
pub struct PlanNotesInput {
    #[el(span, class = "text-gray-400")]
    #[default("Notes (excluded by filter)")]
    pub label: &'static str,
    #[el(
        input,
        type = "text",
        class = "w-full rounded bg-gray-800 px-3 py-1.5 text-white",
        bind(PlanAuditSignals::PLAN_NOTES)
    )]
    pub input: (),
}

#[derive(Element)]
pub struct AuditReadouts {
    #[el(div, class = "min-h-24 rounded bg-gray-800/70 p-3 space-y-1")]
    #[default(EffectSummaryCard::new())]
    pub summary: EffectSummaryCard,
    #[el(div, class = "min-h-24 rounded bg-gray-800/70 p-3 space-y-1")]
    #[default(PatchLogCard::new())]
    pub log: PatchLogCard,
}

#[derive(Element)]
pub struct EffectSummaryCard {
    #[el(p, class = "text-xs uppercase text-gray-400")]
    #[default("data-effect Summary")]
    pub title: &'static str,
    #[el(p, class = "font-mono tabular-nums text-green-300", text(PlanAuditSignals::AUDIT_SUMMARY))]
    pub value: (),
}

#[derive(Element)]
pub struct PatchLogCard {
    #[el(p, class = "text-xs uppercase text-gray-400")]
    #[default("data-on-signal-patch (filtered)")]
    pub title: &'static str,
    #[el(p, class = "font-mono text-xs text-cyan-300 break-all", text(PlanAuditSignals::AUDIT_LAST_LOG))]
    pub value: (),
}

#[derive(Element)]
pub struct PeekComparison {
    #[el(
        span,
        class = "font-mono tabular-nums text-gray-300",
        text(RawExpr(format!(
            "'Snapshot #' + $auditSnapshotTick + ' (@peek seats=' + {} + ')'",
            Peek(PlanAuditSignals::PLAN_SEATS)
        )))
    )]
    pub readout: (),
    #[el(
        button,
        type = "button",
        class = "shrink-0 rounded bg-purple-700 hover:bg-purple-600 px-2.5 py-1 text-xs text-white",
        On::new(Event::Click, RawExpr("$auditSnapshotTick++"))
    )]
    #[default("Refresh @peek Snapshot")]
    pub button: &'static str,
}

#[derive(Element)]
pub struct FilteredJsonBox {
    #[el(p, class = "text-xs text-gray-400")]
    #[default("data-json-signals__terse (filtered to ^plan)")]
    pub heading: &'static str,
    #[el(
        pre,
        class = "min-h-12 flex items-center rounded bg-gray-950 p-3 text-xs text-cyan-300 overflow-x-auto",
        JsonSignals {
            filter: SignalFilter {
                include: Some("^plan"),
                exclude: None,
            },
            terse: true,
        }
    )]
    pub json: (),
}

const SOURCE: &str = r#"// Watch only planTier and planSeats — edits to planNotes never trigger the audit handler:
OnSignalPatchFilter::new(SignalFilter { include: Some("^plan(Tier|Seats)$"), exclude: None })
OnSignalPatch {
    debounce: Some(Duration::from_millis(120)),
    ..OnSignalPatch::new(RawExpr("$auditHits++; $auditLastLog = 'Patch #' + $auditHits + ': ' + JSON.stringify(patch)"))
}

// Read $planSeats non-reactively with @peek and inspect ^plan signals with data-json-signals__terse:
Peek(PlanAuditSignals::PLAN_SEATS)
JsonSignals { filter: SignalFilter { include: Some("^plan"), exclude: None }, terse: true }"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-computed",
    "data-on-signal-patch",
    "data-on-signal-patch-filter",
    "data-effect",
    "data-json-signals",
    "data-text",
    "data-on",
];

pub struct SignalAudit;

impl SignalAudit {
    pub fn page() -> ExamplePage<PlanAuditPlayground> {
        ExamplePage::new(
            "Plan Configurator & Signal Audit",
            "Demonstrates filtered signal-patch auditing, reactive side effects with data-effect, terse signal inspection via data-json-signals, and non-reactive reads with @peek.",
            ATTRIBUTES,
            PlanAuditPlayground::new(),
            SOURCE,
            Some((
                super::svg_gauge::SvgGaugePageUrl.path(),
                "Cluster Telemetry & SVG Morphing",
            )),
            Some((
                super::event_lab::EventLabPageUrl.path(),
                "Command Menu & Event Bus",
            )),
        )
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Plan Configurator & Signal Audit", Self::page())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_audit_renders_patch_filter_effect_json_signals_and_peek() {
        let html = SignalAudit::page().to_string();
        assert!(html.contains(r#"data-on-signal-patch-filter="{include: /^plan(Tier|Seats)$/}"#));
        assert!(html.contains("data-on-signal-patch__debounce.120ms="));
        assert!(html.contains("data-effect="));
        assert!(html.contains(r#"data-json-signals__terse="{include: /^plan/}""#));
        assert!(html.contains("@peek(() =&gt; $planSeats)"));
        assert!(html.contains("data-computed:plan-monthly="));
    }
}
