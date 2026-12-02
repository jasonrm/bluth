use std::time::Duration;

use axum::response::IntoResponse;
use bluth::datastar::{
    ErrorText, Event, On, PatchSignals, attr as ds_attr, bind, class_when, computed, indicator,
    show, style as ds_style, text,
};
use bluth::{ComputedKey, Element, NotEmpty, RawExpr, Route, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

pub const PASS_SCORE: ComputedKey<u32> = ComputedKey::new("passScore");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/signup-check")]
pub struct SignupCheckPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/examples/signup-check/validate")]
pub struct SignupValidateUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/examples/signup-check/submit")]
pub struct SignupSubmitUrl;

const RESERVED_HANDLES: &[&str] = &["admin", "root", "bluth", "datastar", "system"];

#[derive(Debug, Default, Clone, PartialEq, Eq, Signals)]
pub struct SignupSignals {
    pub signup_handle: String,
    pub signup_email: String,
    pub signup_pass: String,
    pub signup_handle_error: String,
    pub signup_email_error: String,
    pub signup_busy: bool,
    pub signup_banner: String,
}

#[derive(Element)]
#[el(
    form,
    novalidate = true,
    class = "space-y-4",
    indicator(SignupSignals::SIGNUP_BUSY),
    computed(
        PASS_SCORE,
        RawExpr("($signupPass.length >= 8 ? 35 : $signupPass.length * 4) + (/[A-Z]/.test($signupPass) ? 20 : 0) + (/[0-9]/.test($signupPass) ? 20 : 0) + (/[^A-Za-z0-9]/.test($signupPass) ? 25 : 0)")
    ),
    On {
        prevent: true,
        ..On::new(Event::Submit, SignupSubmitUrl)
    }
)]
pub struct SignupForm {
    #[attr(signals)]
    #[default(SignupSignals::default())]
    pub signals: SignupSignals,
    #[el(div, class = "grid sm:grid-cols-2 gap-4")]
    #[default(SignupIdentityFields::new())]
    pub identity: SignupIdentityFields,
    #[el(div, class = "space-y-2")]
    #[default(SignupPasswordField::new())]
    pub password: SignupPasswordField,
    #[el(div, class = "flex items-center gap-3 h-9")]
    #[default(SignupSubmitRow::new())]
    pub submit_row: SignupSubmitRow,
    #[el(div, class = "min-h-10 flex items-center")]
    #[el(
        p,
        class = "w-full rounded bg-green-950/70 border border-green-800 px-3 py-2 text-sm text-green-300",
        show(NotEmpty(SignupSignals::SIGNUP_BANNER)),
        text(SignupSignals::SIGNUP_BANNER)
    )]
    pub banner: (),
}

#[derive(Element)]
pub struct SignupIdentityFields {
    #[el(div, class = "space-y-1")]
    #[default(HandleField::new())]
    pub handle: HandleField,
    #[el(div, class = "space-y-1")]
    #[default(EmailField::new())]
    pub email: EmailField,
}

#[derive(Element)]
pub struct HandleField {
    #[el(label, class = "block text-xs text-gray-400")]
    #[default("Handle (try 'admin' or 'bluth')")]
    pub label: &'static str,
    #[el(
        input,
        type = "text",
        placeholder = "gopher_42",
        class = "w-full h-9 rounded bg-gray-800 border border-gray-700 px-3 text-white",
        bind(SignupSignals::SIGNUP_HANDLE),
        indicator(SignupSignals::SIGNUP_BUSY),
        class_when("border-rose-500", SignupSignals::SIGNUP_HANDLE_ERROR),
        ds_attr("aria-invalid", RawExpr("String(Boolean($signupHandleError))")),
        On {
            debounce: Some(Duration::from_millis(300)),
            ..On::new(Event::Input, SignupValidateUrl)
        }
    )]
    pub input: (),
    #[el(div, class = "min-h-5")]
    #[el(p, class = "text-xs text-rose-400", ErrorText(SignupSignals::SIGNUP_HANDLE_ERROR))]
    pub error: (),
}

#[derive(Element)]
pub struct EmailField {
    #[el(label, class = "block text-xs text-gray-400")]
    #[default("Work Email")]
    pub label: &'static str,
    #[el(
        input,
        type = "email",
        placeholder = "you@company.dev",
        class = "w-full h-9 rounded bg-gray-800 border border-gray-700 px-3 text-white",
        bind(SignupSignals::SIGNUP_EMAIL),
        indicator(SignupSignals::SIGNUP_BUSY),
        class_when("border-rose-500", SignupSignals::SIGNUP_EMAIL_ERROR),
        ds_attr("aria-invalid", RawExpr("String(Boolean($signupEmailError))")),
        On {
            debounce: Some(Duration::from_millis(300)),
            ..On::new(Event::Input, SignupValidateUrl)
        }
    )]
    pub input: (),
    #[el(div, class = "min-h-5")]
    #[el(p, class = "text-xs text-rose-400", ErrorText(SignupSignals::SIGNUP_EMAIL_ERROR))]
    pub error: (),
}

#[derive(Element)]
pub struct SignupPasswordField {
    #[el(div, class = "flex items-center justify-between text-xs")]
    #[default(PasswordHeader::new())]
    pub header: PasswordHeader,
    #[el(
        input,
        type = "password",
        placeholder = "At least 8 chars, mixed case & symbol",
        class = "w-full h-9 rounded bg-gray-800 border border-gray-700 px-3 text-white",
        bind(SignupSignals::SIGNUP_PASS)
    )]
    pub input: (),
    #[el(div, class = "h-2 w-full rounded bg-gray-800 overflow-hidden")]
    #[default(PasswordMeterFill::new())]
    pub meter: PasswordMeterFill,
}

#[derive(Element)]
pub struct PasswordMeterFill {
    #[el(
        div,
        class = "h-full transition-all duration-300",
        ds_style("width", RawExpr("Math.min($passScore, 100) + '%'")),
        ds_style(
            "background-color",
            RawExpr("$passScore >= 75 ? '#22c55e' : $passScore >= 40 ? '#eab308' : '#ef4444'")
        )
    )]
    pub fill: (),
}

#[derive(Element)]
pub struct PasswordHeader {
    #[el(label, class = "text-gray-400")]
    #[default("Passphrase")]
    pub label: &'static str,
    #[el(
        span,
        class = "w-28 text-right font-mono text-gray-300 tabular-nums",
        text(RawExpr("'strength ' + Math.min($passScore, 100) + '%'"))
    )]
    pub score: (),
}

#[derive(Element)]
pub struct SignupSubmitRow {
    #[el(
        button,
        type = "submit",
        class = "rounded bg-green-700 hover:bg-green-600 disabled:opacity-40 px-4 py-1.5 text-sm text-white",
        ds_attr(
            "disabled",
            RawExpr("$signupBusy || Boolean($signupHandleError) || Boolean($signupEmailError) || $signupHandle.length < 3 || $passScore < 55")
        )
    )]
    #[default("Create Account")]
    pub submit: &'static str,
    #[el(span, class = "text-xs text-amber-300", show(SignupSignals::SIGNUP_BUSY))]
    #[default("Checking availability…")]
    pub checking: &'static str,
}

const SOURCE: &str = r#"// Debounced server validation on input + client-side computed strength bar:
On { debounce: Some(Duration::from_millis(300)), ..On::new(Event::Input, SignupValidateUrl) }
computed(PASS_SCORE, RawExpr("($signupPass.length >= 8 ? 35 : ...)"))
ds::style("width", RawExpr("Math.min($passScore, 100) + '%'"))
ErrorText(SignupSignals::SIGNUP_HANDLE_ERROR)"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-computed",
    "data-text",
    "data-show",
    "data-class",
    "data-style",
    "data-attr",
    "data-indicator",
    "data-on",
];

pub struct SignupCheck;

impl SignupCheck {
    pub fn check_handle(handle: &str) -> String {
        let trimmed = handle.trim().to_lowercase();
        if trimmed.is_empty() {
            return String::new();
        }
        if trimmed.len() < 3 {
            return "Handle must be at least 3 characters.".to_owned();
        }
        if !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return "Use only letters, numbers, `-`, or `_`.".to_owned();
        }
        if RESERVED_HANDLES.contains(&trimmed.as_str()) {
            return format!("`{trimmed}` is reserved — pick another handle.");
        }
        String::new()
    }

    pub fn check_email(email: &str) -> String {
        let trimmed = email.trim();
        if trimmed.is_empty() {
            return String::new();
        }
        match trimmed.split_once('@') {
            Some((local, domain)) if !local.is_empty() && domain.contains('.') => String::new(),
            _ => "Enter a valid email address with a domain.".to_owned(),
        }
    }

    pub fn page() -> ExamplePage<SignupForm> {
        ExamplePage::new(
            "Live Handle & Password Signup",
            "Server-side handle availability and email validation over debounced @post combined with a live client-side computed passphrase meter driven by data-style.",
            ATTRIBUTES,
            SignupForm::new(),
            SOURCE,
            Some((
                super::inventory_table::InventoryTablePageUrl.path(),
                "Editable Rack Inventory",
            )),
            Some((
                super::activity_feed::ActivityFeedPageUrl.path(),
                "Deployment Activity Feed",
            )),
        )
    }

    pub fn validate_reply(handle: &str, email: &str) -> PatchSignals<impl bluth::SignalPatch + use<>> {
        PatchSignals::new((
            (SignupSignals::SIGNUP_HANDLE_ERROR, Self::check_handle(handle)),
            (SignupSignals::SIGNUP_EMAIL_ERROR, Self::check_email(email)),
            (SignupSignals::SIGNUP_BUSY, false),
        ))
    }

    pub fn submit_reply(signals: &SignupSignals) -> PatchSignals<impl bluth::SignalPatch + use<>> {
        let handle_err = if signals.signup_handle.trim().is_empty() {
            "Handle is required.".to_owned()
        } else {
            Self::check_handle(&signals.signup_handle)
        };
        let email_err = if signals.signup_email.trim().is_empty() {
            "Email is required.".to_owned()
        } else {
            Self::check_email(&signals.signup_email)
        };
        let banner = if handle_err.is_empty() && email_err.is_empty() {
            format!(
                "Reserved @{} for {} — welcome aboard.",
                signals.signup_handle.trim(),
                signals.signup_email.trim()
            )
        } else {
            String::new()
        };
        PatchSignals::new((
            (SignupSignals::SIGNUP_HANDLE_ERROR, handle_err),
            (SignupSignals::SIGNUP_EMAIL_ERROR, email_err),
            (SignupSignals::SIGNUP_BANNER, banner),
            (SignupSignals::SIGNUP_BUSY, false),
        ))
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Live Handle & Password Signup", Self::page())
    }

    pub async fn validate(
        Signal(SignupSignals {
            signup_handle,
            signup_email,
            ..
        }): Signal<SignupSignals>,
    ) -> impl IntoResponse {
        Self::validate_reply(&signup_handle, &signup_email)
    }

    pub async fn submit(Signal(signals): Signal<SignupSignals>) -> impl IntoResponse {
        Self::submit_reply(&signals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn signup_form_renders_debounce_computed_style_and_error_text() {
        let html = SignupCheck::page().to_string();
        assert!(html.contains("data-computed:pass-score="));
        assert!(html.contains(r#"data-on:input__debounce.300ms="@post('/examples/signup-check/validate')""#));
        assert!(html.contains(r#"data-class:border-rose-500="$signupHandleError""#));
        assert!(html.contains(r#"data-style:width="Math.min($passScore, 100) + '%'""#));
        assert!(html.contains(r#"data-show="$signupHandleError" data-text="$signupHandleError""#));
    }

    #[test]
    fn validate_reply_rejects_reserved_handle_and_accepts_valid_inputs() {
        let bad: SseTranscript = SignupCheck::validate_reply("bluth", "invalid")
            .to_string()
            .parse()
            .expect("bad");
        assert!(
            !bad.signal(SignupSignals::SIGNUP_HANDLE_ERROR)
                .expect("handle err")
                .is_empty()
        );
        assert!(
            !bad.signal(SignupSignals::SIGNUP_EMAIL_ERROR)
                .expect("email err")
                .is_empty()
        );

        let good: SseTranscript = SignupCheck::validate_reply("rustacean", "dev@bluth.rs")
            .to_string()
            .parse()
            .expect("good");
        assert_eq!(
            good.signal(SignupSignals::SIGNUP_HANDLE_ERROR)
                .expect("handle ok"),
            ""
        );
        assert_eq!(
            good.signal(SignupSignals::SIGNUP_EMAIL_ERROR)
                .expect("email ok"),
            ""
        );
    }
}
