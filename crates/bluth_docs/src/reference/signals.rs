use bluth::datastar::{
    Event, InitialSignals, JsonSignals, On, Peek, SetAll, SignalFilter, ToggleAll, bind, computed,
    text,
};
use bluth::{Assign, ComputedKey, Element, RawExpr, Signals};

use super::ExampleCard;

pub const REF_DOUBLED: ComputedKey<i32> = ComputedKey::new("refDoubled");

#[derive(Debug, Default, Signals)]
pub struct SignalsDemo {
    pub ref_name: String,
    pub ref_count: i32,
    pub ref_flag_a: bool,
    pub ref_flag_b: bool,
    pub ref_peek_trigger: i32,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct SignalsPlayground {
    #[attr]
    #[default(InitialSignals {
        only_if_missing: true,
        ..InitialSignals::new(SignalsDemo {
            ref_name: "Bluth".to_owned(),
            ref_count: 2,
            ref_flag_a: true,
            ref_flag_b: false,
            ref_peek_trigger: 1,
        })
    })]
    init: InitialSignals<SignalsDemo>,
    #[el(div, computed(REF_DOUBLED, RawExpr("$refCount * 2")))]
    computed_node: (),
    #[el(div, class = "flex flex-wrap gap-2 items-center")]
    #[default(SignalsControls::new())]
    controls: SignalsControls,
    #[el(div, class = "grid sm:grid-cols-2 gap-3 text-sm")]
    #[default(SignalsReadouts::new())]
    readouts: SignalsReadouts,
    #[el(
        pre,
        class = "rounded bg-gray-950 p-3 text-xs text-cyan-300 overflow-x-auto",
        JsonSignals {
            filter: SignalFilter {
                include: Some("^ref"),
                exclude: None,
            },
            terse: true,
        }
    )]
    inspector: (),
}

#[derive(Element)]
struct SignalsControls {
    #[el(
        input,
        type = "text",
        placeholder = "Your name…",
        class = "rounded bg-gray-800 px-3 py-1.5 text-white",
        bind(SignalsDemo::REF_NAME)
    )]
    name_input: (),
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 px-3 py-1.5 text-white text-sm",
        On::new(Event::Click, RawExpr("$refCount++"))
    )]
    #[default("+1 count")]
    inc: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-gray-700 px-3 py-1.5 text-white text-sm",
        On::new(Event::Click, Assign(SignalsDemo::REF_COUNT, 0))
    )]
    #[default("Reset")]
    reset: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-indigo-700 px-3 py-1.5 text-white text-sm",
        On::new(
            Event::Click,
            ToggleAll {
                filter: SignalFilter {
                    include: Some("^refFlag"),
                    exclude: None,
                },
            }
        )
    )]
    #[default("@toggleAll flags")]
    toggle: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-amber-700 px-3 py-1.5 text-white text-sm",
        On::new(
            Event::Click,
            SetAll {
                value: false,
                filter: SignalFilter {
                    include: Some("^refFlag"),
                    exclude: None,
                },
            }
        )
    )]
    #[default("@setAll false")]
    clear_flags: &'static str,
    #[el(
        button,
        type = "button",
        class = "rounded bg-purple-700 px-3 py-1.5 text-white text-sm",
        On::new(Event::Click, RawExpr("$refPeekTrigger++"))
    )]
    #[default("Re-read @peek")]
    peek_btn: &'static str,
}

#[derive(Element)]
struct SignalsReadouts {
    #[el(p, class = "rounded bg-gray-800/70 p-2")]
    #[el(span, text(SignalsDemo::REF_NAME))]
    name_out: (),
    #[el(p, class = "rounded bg-gray-800/70 p-2")]
    #[el(span, text(RawExpr("'count=' + $refCount + ', doubled=' + $refDoubled")))]
    computed_out: (),
    #[el(p, class = "rounded bg-gray-800/70 p-2 sm:col-span-2")]
    #[el(
        span,
        text(RawExpr(format!(
            "'trigger=' + $refPeekTrigger + ', peeked count=' + {}",
            Peek(SignalsDemo::REF_COUNT)
        )))
    )]
    peek_out: (),
}

const SIGNALS_SOURCE: &str = r#"InitialSignals { only_if_missing: true, ..InitialSignals::new(SignalsDemo::default()) }
bind(SignalsDemo::REF_NAME)
computed(REF_DOUBLED, RawExpr("$refCount * 2"))
text(SignalsDemo::REF_NAME)
JsonSignals { filter: SignalFilter { include: Some("^ref"), exclude: None }, terse: true }
ToggleAll { filter: SignalFilter { include: Some("^refFlag"), exclude: None } }
SetAll { value: false, filter: SignalFilter { include: Some("^refFlag"), exclude: None } }
Peek(SignalsDemo::REF_COUNT)"#;

#[derive(Element)]
#[el(section, id = "signals", class = "mb-10 space-y-4")]
pub struct SignalsGroup {
    #[el(h2, class = "text-2xl font-semibold text-white")]
    #[default("Signals, Binding & Actions")]
    pub heading: &'static str,
    #[el]
    #[default(ExampleCard::new(
        "data-signals, data-bind, data-computed, data-text, data-json-signals, @peek, @setAll, @toggleAll",
        SignalsPlayground::new(),
        SIGNALS_SOURCE,
    ))]
    pub card: ExampleCard<SignalsPlayground>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signals_group_renders_all_signal_attributes_and_actions() {
        let html = SignalsGroup::new().to_string();
        assert!(html.contains("data-signals__ifmissing="));
        assert!(html.contains(r#"data-bind="refName""#));
        assert!(html.contains(r#"data-computed:ref-doubled="$refCount * 2""#));
        assert!(html.contains(r#"data-text="$refName""#));
        assert!(html.contains(r#"data-json-signals__terse="{include: /^ref/}""#));
        assert!(html.contains(r#"@toggleAll({include: /^refFlag/})"#));
        assert!(html.contains(r#"@setAll(false, {include: /^refFlag/})"#));
        assert!(html.contains("@peek(() =&gt; $refCount)"));
    }
}
