use axum::response::IntoResponse;
use bluth::datastar::{
    ErrorText, Event, On, PatchSignals, attr as ds_attr, bind, class_when, indicator, ref_, show,
    style as ds_style, text,
};
use bluth::{Element, NotEmpty, RawExpr, Route, Signal, Signals};

use super::ExampleCard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/reference/validate")]
pub struct ValidateUrl;

#[derive(Debug, Default, Signals)]
pub struct DomSignals {
    pub dom_email: String,
    pub dom_highlight: bool,
    pub dom_validating: bool,
    pub dom_error: Option<String>,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct DomPlayground {
    #[attr(signals)]
    #[default(DomSignals::default())]
    signals: DomSignals,
    #[el(div, class = "flex flex-wrap gap-3 items-center")]
    #[default(DomControls::new())]
    row: DomControls,
    #[el(
        div,
        class = "rounded border border-gray-700 p-3 transition-colors",
        ref_("domPreviewBox"),
        class_when("ring-2", DomSignals::DOM_HIGHLIGHT),
        ds_style("background-color", RawExpr("$domHighlight ? '#14532d' : ''")),
        ds_attr("aria-busy", DomSignals::DOM_VALIDATING)
    )]
    #[default(DomPreview::new())]
    preview: DomPreview,
    #[el(
        p,
        class = "text-sm text-rose-400",
        ErrorText(DomSignals::DOM_ERROR)
    )]
    error: (),
}

#[derive(Element)]
struct DomControls {
    #[el(
        form,
        class = "flex flex-wrap gap-2 items-center",
        On { prevent: true, ..On::new(Event::Submit, ValidateUrl) }
    )]
    #[default(ValidateForm::new())]
    form: ValidateForm,
    #[el(label, class = "flex items-center gap-2 text-sm text-gray-300")]
    #[default(HighlightToggle::new())]
    toggle_label: HighlightToggle,
}

#[derive(Element)]
struct ValidateForm {
    #[el(
        input,
        type = "email",
        placeholder = "you@example.com",
        class = "rounded bg-gray-800 px-3 py-1.5 text-white",
        bind(DomSignals::DOM_EMAIL),
        indicator(DomSignals::DOM_VALIDATING)
    )]
    email: (),
    #[el(
        button,
        type = "submit",
        class = "rounded bg-green-700 px-3 py-1.5 text-white text-sm",
        ds_attr("disabled", DomSignals::DOM_VALIDATING)
    )]
    #[default("Validate via SSE")]
    submit: &'static str,
}

#[derive(Element)]
struct HighlightToggle {
    #[el(input, type = "checkbox", bind(DomSignals::DOM_HIGHLIGHT))]
    checkbox: (),
    #[el]
    #[default("Highlight preview")]
    label: &'static str,
}

#[derive(Element)]
struct DomPreview {
    #[el(p, class = "text-sm text-gray-300")]
    #[el(
        span,
        text(RawExpr("'ref tag: ' + ($domPreviewBox ? $domPreviewBox.tagName : '')"))
    )]
    ref_tag: (),
    #[el(
        p,
        class = "text-xs text-green-300 mt-1",
        show(NotEmpty(DomSignals::DOM_EMAIL)),
        text(DomSignals::DOM_EMAIL)
    )]
    typed_email: (),
    #[el(
        p,
        class = "text-xs text-amber-300 mt-1",
        show(DomSignals::DOM_VALIDATING)
    )]
    #[default("Checking…")]
    loading: &'static str,
}

const DOM_SOURCE: &str = r#"show(NotEmpty(DomSignals::DOM_EMAIL))
class_when("ring-2", DomSignals::DOM_HIGHLIGHT)
ds::attr("disabled", DomSignals::DOM_VALIDATING)
ds::style("background-color", RawExpr("$domHighlight ? '#14532d' : ''"))
ref_("domPreviewBox")
indicator(DomSignals::DOM_VALIDATING)
ErrorText(DomSignals::DOM_ERROR)"#;

#[derive(Element)]
#[el(section, id = "dom", class = "mb-10 space-y-4")]
pub struct DomGroup {
    #[el(h2, class = "text-2xl font-semibold text-white")]
    #[default("DOM Projection, Indicators & Validation")]
    pub heading: &'static str,
    #[el]
    #[default(ExampleCard::new(
        "data-show, data-class, data-attr, data-style, data-ref, data-indicator, ErrorText",
        DomPlayground::new(),
        DOM_SOURCE,
    ))]
    pub card: ExampleCard<DomPlayground>,
}

pub struct DomDemo;

impl DomDemo {
    pub fn validate_reply(email: &str) -> PatchSignals<(bluth::SignalKey<Option<String>>, Option<&'static str>)> {
        let error = if email.contains('@') && email.contains('.') {
            None
        } else {
            Some("Enter a valid email address containing `@` and `.`")
        };
        PatchSignals::new((DomSignals::DOM_ERROR, error))
    }

    pub async fn validate(
        Signal(DomSignals { dom_email, .. }): Signal<DomSignals>,
    ) -> impl IntoResponse {
        Self::validate_reply(&dom_email)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn dom_group_renders_dom_projection_attributes() {
        let html = DomGroup::new().to_string();
        assert!(html.contains(r#"data-ref="domPreviewBox""#));
        assert!(html.contains(r#"data-class:ring-2="$domHighlight""#));
        assert!(html.contains(r#"data-style:background-color="$domHighlight ? '#14532d' : ''""#));
        assert!(html.contains(r#"data-attr:aria-busy="$domValidating""#));
        assert!(html.contains(r#"data-attr:disabled="$domValidating""#));
        assert!(html.contains(r#"data-indicator="domValidating""#));
        assert!(html.contains(r#"data-show="$domEmail.length &gt; 0""#));
        assert!(html.contains(r#"data-show="$domError" data-text="$domError""#));
    }

    #[test]
    fn validate_reply_sets_or_clears_error_signal() {
        let bad: SseTranscript = DomDemo::validate_reply("nope")
            .to_string()
            .parse()
            .expect("transcript");
        assert!(bad.signal(DomSignals::DOM_ERROR).expect("err").is_some());

        let good: SseTranscript = DomDemo::validate_reply("a@b.dev")
            .to_string()
            .parse()
            .expect("transcript");
        assert_eq!(good.signal(DomSignals::DOM_ERROR).expect("ok"), None);
    }
}
