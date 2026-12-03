use crate::attr::{ClassNames, classes};
use crate::el::{a, div};
use crate::{ClassTokens, Element, attr};

#[test]
fn class_names_renders_plain_escaped_attr_and_empty_tokens() {
    assert_eq!(ClassNames(("btn", "px-4", "", "  py-2  ")).to_string(), "btn px-4 py-2");
    assert_eq!(ClassNames(()).to_string(), "");
    assert_eq!(ClassNames(None::<&str>).to_string(), "");
    assert_eq!(ClassNames(r#"a "b" & c"#).to_string(), r#"a "b" & c"#);
    assert_eq!(
        div(attr::custom("data-classes", ClassNames(r#"a "b""#)), ()).to_string(),
        r#"<div data-classes="a &quot;b&quot;"></div>"#
    );
    assert_eq!(
        div(classes(ClassNames(("a", "b"))), ()).to_string(),
        r#"<div class="a b"></div>"#
    );
}

#[test]
fn derive_class_tokens_enums_with_base_tuples_structs_and_unstyled_variants() {
    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("inline-flex items-center")]
    enum Pill<T = &'static str> {
        #[default]
        #[class("bg-blue-600", "text-white")]
        Primary,
        Unstyled,
        #[class("border")]
        Custom(T),
        #[class("gap-1", when(elevated: true, tone: "warn") => "shadow-md")]
        Rich {
            #[data]
            tone: &'static str,
            #[class(true = "ring-1", false = "ring-0")]
            elevated: bool,
        },
    }

    assert_eq!(
        ClassNames(Pill::<&str>::default()).to_string(),
        "inline-flex items-center bg-blue-600 text-white"
    );
    assert_eq!(
        ClassNames(Pill::<&str>::Unstyled).to_string(),
        "inline-flex items-center"
    );
    assert_eq!(
        ClassNames(Pill::Custom("border-amber-500")).to_string(),
        "inline-flex items-center border border-amber-500"
    );
    assert_eq!(
        ClassNames(Pill::<&str>::Rich {
            tone: "warn",
            elevated: true,
        })
        .to_string(),
        "inline-flex items-center gap-1 ring-1 shadow-md"
    );
    assert_eq!(
        ClassNames(Pill::<&str>::Rich {
            tone: "warn",
            elevated: false,
        })
        .to_string(),
        "inline-flex items-center gap-1 ring-0"
    );
}

#[test]
fn derive_class_tokens_structs_compounds_composition_and_synthesized_defaults() {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Intent {
        #[default]
        #[class("bg-blue-500 text-white border-transparent")]
        Primary,
        #[class("bg-white text-gray-800 border-gray-400")]
        Secondary,
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Size {
        #[class("text-sm py-1 px-2")]
        Small,
        #[default]
        #[class("text-base py-2 px-4")]
        Medium,
    }

    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class(
        "font-semibold border rounded",
        when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-600",
        when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-100",
        when(intent: Intent::Primary | Intent::Secondary, size: Size::Medium) => "uppercase",
    )]
    struct ButtonStyle {
        intent: Intent,
        size: Size,
        #[class(true = "opacity-50 cursor-not-allowed", false = "cursor-pointer")]
        disabled: bool,
    }

    // Per-component defaults reusing the same Intent and Size enums
    #[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("inline-flex rounded-full font-medium")]
    struct BadgeStyle {
        #[default(Intent::Secondary)]
        intent: Intent,
        #[default(Size::Small)]
        size: Size,
    }

    // Partial defaults synthesize `new(required)` without requiring Default on `tone`
    #[derive(Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum AlertTone {
        #[class("border-green-500")]
        Success,
        #[class("border-rose-500")]
        Danger,
    }

    #[derive(Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("rounded border")]
    struct AlertStyle<X = ()> {
        tone: AlertTone,
        #[default(Size::Small)]
        size: Size,
        #[default(())]
        extra: X,
    }

    // Composition: embedding BoxStyle inside CardStyle
    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Padding {
        None,
        #[default]
        #[class("p-4")]
        Md,
    }

    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("box-border")]
    struct BoxStyle {
        padding: Padding,
    }

    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Shadow {
        #[default]
        #[class("shadow-md")]
        Md,
        #[class("shadow-xl")]
        Xl,
    }

    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("rounded border", when(spacing: BoxStyle { padding: Padding::None, .. }) => "overflow-hidden")]
    struct CardStyle {
        spacing: BoxStyle,
        shadow: Shadow,
    }

    // Bare #[default] on generic field
    #[derive(Clone, Copy, PartialEq, Eq, ClassTokens)]
    struct WrappedStyle<T> {
        #[default]
        inner: T,
    }

    assert_eq!(
        ClassNames(ButtonStyle::default()).to_string(),
        "font-semibold border rounded bg-blue-500 text-white border-transparent text-base py-2 px-4 cursor-pointer hover:bg-blue-600 uppercase"
    );
    assert_eq!(
        ClassNames(ButtonStyle {
            intent: Intent::Secondary,
            size: Size::Small,
            disabled: true,
        })
        .to_string(),
        "font-semibold border rounded bg-white text-gray-800 border-gray-400 text-sm py-1 px-2 opacity-50 cursor-not-allowed"
    );
    assert_eq!(
        ClassNames(BadgeStyle::default()).to_string(),
        "inline-flex rounded-full font-medium bg-white text-gray-800 border-gray-400 text-sm py-1 px-2"
    );
    assert_eq!(BadgeStyle::new(), BadgeStyle::default());
    assert_eq!(
        ClassNames(AlertStyle::new(AlertTone::Danger)).to_string(),
        "rounded border border-rose-500 text-sm py-1 px-2"
    );
    assert_eq!(
        ClassNames(AlertStyle {
            extra: "mt-2",
            ..AlertStyle {
                tone: AlertTone::Success,
                size: Size::Medium,
                extra: "",
            }
        })
        .to_string(),
        "rounded border border-green-500 text-base py-2 px-4 mt-2"
    );
    assert_eq!(
        ClassNames(CardStyle {
            spacing: BoxStyle {
                padding: Padding::None,
            },
            shadow: Shadow::Xl,
        })
        .to_string(),
        "rounded border box-border shadow-xl overflow-hidden"
    );
    assert_eq!(
        ClassNames(WrappedStyle::<BadgeStyle>::default()).to_string(),
        ClassNames(BadgeStyle::default()).to_string()
    );
}

#[test]
fn shape_a_and_shape_b_components_share_variants_and_compound_rules() {
    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Intent {
        #[default]
        #[class("bg-blue-600 text-white")]
        Primary,
        #[class("bg-gray-200 text-gray-900")]
        Secondary,
    }

    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    enum Size {
        #[class("px-2 py-1 text-sm")]
        Small,
        #[default]
        #[class("px-4 py-2 text-base")]
        Medium,
    }

    // Shape A: reusable style struct shared across <button>, <a>, and raw el::a
    #[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class(
        "font-semibold rounded",
        when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-700",
        when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-300",
    )]
    struct ButtonStyle {
        intent: Intent,
        size: Size,
        #[class(true = "opacity-50 cursor-not-allowed")]
        disabled: bool,
    }

    #[derive(Element)]
    #[el(a)]
    struct ButtonLink<C = &'static str> {
        #[attr(href)]
        href: &'static str,
        #[attr(class)]
        #[default]
        style: ButtonStyle,
        #[attr(class)]
        #[default("")]
        class: &'static str,
        #[el]
        label: C,
    }

    // Shape B: flat variant fields, HTML-state boolean + classes, standalone bool class, compound rules
    #[derive(Element)]
    #[el(
        button,
        type = "button",
        class = "font-semibold rounded",
        when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-700",
        when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-300",
        when(intent: Intent::Primary | Intent::Secondary, size: Size::Medium) => "tracking-wide",
    )]
    struct Button<C = &'static str> {
        #[attr(class)]
        #[default(Intent::Primary)]
        intent: Intent,
        #[attr(class)]
        #[default(Size::Medium)]
        size: Size,
        #[attr(disabled)]
        #[class(true = "opacity-50 cursor-not-allowed")]
        #[default(false)]
        disabled: bool,
        #[class(true = "w-full", false = "w-auto")]
        #[default(false)]
        full_width: bool,
        #[attr(class)]
        #[default("")]
        class: &'static str,
        #[el]
        label: C,
    }

    // Multi-slot Element with `when(...)` on a child wrapper
    #[derive(Element)]
    #[el(article, class = "rounded border")]
    struct Notice {
        #[attr(class)]
        #[default(Intent::Primary)]
        intent: Intent,
        #[el(header, class = "px-4 py-2", when(intent: Intent::Primary) => "border-b border-blue-500")]
        title: &'static str,
        #[el(p, class = "p-4")]
        body: &'static str,
    }

    assert_eq!(
        Button::new("Save").to_string(),
        r#"<button type="button" class="font-semibold rounded bg-blue-600 text-white px-4 py-2 text-base w-auto hover:bg-blue-700 tracking-wide">Save</button>"#
    );
    assert_eq!(
        Button {
            intent: Intent::Secondary,
            size: Size::Small,
            disabled: true,
            full_width: true,
            class: "mt-2",
            ..Button::new("Locked")
        }
        .to_string(),
        r#"<button type="button" class="font-semibold rounded bg-gray-200 text-gray-900 px-2 py-1 text-sm opacity-50 cursor-not-allowed w-full mt-2" disabled>Locked</button>"#
    );
    assert_eq!(
        ButtonLink {
            style: ButtonStyle {
                intent: Intent::Secondary,
                ..Default::default()
            },
            ..ButtonLink::new("/docs", "Docs")
        }
        .to_string(),
        r#"<a href="/docs" class="font-semibold rounded bg-gray-200 text-gray-900 px-4 py-2 text-base hover:bg-gray-300">Docs</a>"#
    );
    assert_eq!(
        a((attr::href("/x"), classes(ButtonStyle::default())), "Go").to_string(),
        r#"<a href="/x" class="font-semibold rounded bg-blue-600 text-white px-4 py-2 text-base hover:bg-blue-700">Go</a>"#
    );
    assert_eq!(
        Notice::new("Heads up", "Deployed").to_string(),
        r#"<article class="rounded border bg-blue-600 text-white"><header class="px-4 py-2 border-b border-blue-500">Heads up</header><p class="p-4">Deployed</p></article>"#
    );
    assert_eq!(
        Notice {
            intent: Intent::Secondary,
            ..Notice::new("Heads up", "Deployed")
        }
        .to_string(),
        r#"<article class="rounded border bg-gray-200 text-gray-900"><header class="px-4 py-2">Heads up</header><p class="p-4">Deployed</p></article>"#
    );
}
