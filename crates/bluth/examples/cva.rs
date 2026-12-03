use bluth::testing::Pretty;
use bluth::{ClassNames, Element};

/// Reusable UI primitives built once with `#[derive(ClassTokens)]` and `#[derive(Element)]`.
mod ui {
    use bluth::{ClassTokens, Element};

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    pub enum Intent {
        #[default]
        #[class("bg-blue-600 text-white border-transparent")]
        Primary,
        #[class("bg-gray-800 text-gray-100 border-gray-700")]
        Secondary,
        #[class("bg-rose-600 text-white border-transparent")]
        Danger,
        #[class("bg-transparent text-gray-300 border-transparent")]
        Ghost,
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    pub enum Size {
        #[class("px-2.5 py-1 text-xs")]
        Small,
        #[default]
        #[class("px-4 py-2 text-sm")]
        Medium,
        #[class("px-5 py-2.5 text-base")]
        Large,
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    pub enum Padding {
        None,
        #[class("p-3")]
        Compact,
        #[default]
        #[class("p-5")]
        Comfortable,
    }

    /// Shape A: reusable style object shared across `<button>`, `<a>`, or `el::*`.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class(
        "inline-flex items-center justify-center rounded border font-semibold transition-colors",
        when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-500",
        when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-700",
        when(intent: Intent::Danger, disabled: false) => "hover:bg-rose-500",
        when(intent: Intent::Ghost, disabled: false) => "hover:bg-gray-800",
        when(intent: Intent::Primary | Intent::Danger, size: Size::Large) => "tracking-wide",
    )]
    pub struct ButtonStyle {
        pub intent: Intent,
        pub size: Size,
        #[class(true = "opacity-50 cursor-not-allowed")]
        pub disabled: bool,
    }

    /// Per-component defaults reusing the same `Intent` and `Size` enums (`Default` + `new()` synthesized).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("inline-flex items-center rounded-full border font-medium")]
    pub struct BadgeStyle {
        #[default(Intent::Secondary)]
        pub intent: Intent,
        #[default(Size::Small)]
        pub size: Size,
    }

    /// Composed layout style (`BoxStyle` embedded inside `CardStyle`).
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class("box-border")]
    pub struct BoxStyle {
        pub padding: Padding,
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
    #[class(
        "rounded-lg border border-gray-800 bg-gray-900",
        when(spacing: BoxStyle { padding: Padding::None, .. }) => "overflow-hidden",
    )]
    pub struct CardStyle {
        pub spacing: BoxStyle,
        #[class(true = "shadow-lg")]
        pub elevated: bool,
    }

    /// Shape B: flat variant fields directly on `#[derive(Element)]`, with a single `disabled` source of truth.
    #[derive(Element)]
    #[el(
        button,
        type = "button",
        class = "inline-flex items-center justify-center rounded border font-semibold transition-colors",
        when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-500",
        when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-700",
        when(intent: Intent::Danger, disabled: false) => "hover:bg-rose-500",
        when(intent: Intent::Ghost, disabled: false) => "hover:bg-gray-800",
        when(intent: Intent::Primary | Intent::Danger, size: Size::Large) => "tracking-wide",
    )]
    pub struct Button<C = &'static str> {
        #[attr(class)]
        #[default(Intent::Primary)]
        pub intent: Intent,
        #[attr(class)]
        #[default(Size::Medium)]
        pub size: Size,
        #[attr(disabled)]
        #[class(true = "opacity-50 cursor-not-allowed")]
        #[default(false)]
        pub disabled: bool,
        #[class(true = "w-full")]
        #[default(false)]
        pub full_width: bool,
        #[attr(class)]
        #[default("")]
        pub class: &'static str,
        #[el]
        pub label: C,
    }

    /// Link styled identically to a button by reusing `ButtonStyle`.
    #[derive(Element)]
    #[el(a)]
    pub struct ButtonLink<C = &'static str> {
        #[attr(href)]
        pub href: &'static str,
        #[attr(class)]
        #[default]
        pub style: ButtonStyle,
        #[attr(class)]
        #[default("")]
        pub class: &'static str,
        #[el]
        pub label: C,
    }

    /// Pill badge reusing `BadgeStyle`.
    #[derive(Element)]
    #[el(span)]
    pub struct Badge<C = &'static str> {
        #[attr(class)]
        #[default]
        pub style: BadgeStyle,
        #[el]
        pub label: C,
    }

    /// Multi-slot card reusing `CardStyle` and styling its header conditionally via `when(...)`.
    #[derive(Element)]
    #[el(section)]
    pub struct Card<B> {
        #[attr(class)]
        #[default]
        pub style: CardStyle,
        #[el(
            header,
            class = "flex items-center justify-between gap-2 mb-3",
            when(style: CardStyle { spacing: BoxStyle { padding: Padding::None }, .. }) => "px-5 pt-4",
        )]
        pub heading: &'static str,
        #[el]
        pub body: B,
    }
}

use ui::{Badge, BadgeStyle, BoxStyle, Button, ButtonLink, ButtonStyle, Card, CardStyle, Intent, Padding, Size};

#[derive(Element)]
#[el(div, class = "space-y-4")]
struct DeployControls {
    #[el(div, class = "flex flex-wrap gap-2")]
    badges: Vec<Badge>,
    #[el(div, class = "flex flex-wrap items-center gap-2")]
    actions: (Button, Button, Button, ButtonLink),
}

#[derive(Element)]
#[el(div, class = "space-y-6")]
struct ReleaseDashboard {
    #[el]
    deploy: Card<DeployControls>,
    #[el]
    summary: Card<Badge>,
    #[el]
    danger: Card<Button>,
}

fn main() {
    let dashboard = ReleaseDashboard {
        deploy: Card {
            style: CardStyle {
                elevated: true,
                ..Default::default()
            },
            heading: "Production Release v0.6.0",
            body: DeployControls {
                badges: vec![
                    Badge::new("us-west-2"),
                    Badge {
                        style: BadgeStyle {
                            intent: Intent::Primary,
                            ..Default::default()
                        },
                        ..Badge::new("ready")
                    },
                ],
                actions: (
                    Button::new("Deploy Now"),
                    Button {
                        intent: Intent::Secondary,
                        size: Size::Small,
                        ..Button::new("Preview Diff")
                    },
                    Button {
                        disabled: true,
                        ..Button::new("Rollback")
                    },
                    ButtonLink {
                        style: ButtonStyle {
                            intent: Intent::Ghost,
                            size: Size::Small,
                            ..Default::default()
                        },
                        ..ButtonLink::new("/releases/v0.6.0", "Release Notes")
                    },
                ),
            },
        },
        summary: Card {
            style: CardStyle {
                spacing: BoxStyle {
                    padding: Padding::Compact,
                },
                elevated: false,
            },
            heading: "Canary Health",
            body: Badge::new("99.98% ok"),
        },
        danger: Card {
            style: CardStyle {
                spacing: BoxStyle {
                    padding: Padding::None,
                },
                elevated: false,
            },
            heading: "Danger Zone",
            body: Button {
                intent: Intent::Danger,
                size: Size::Large,
                full_width: true,
                class: "rounded-t-none",
                ..Button::new("Delete Environment")
            },
        },
    };

    println!(
        "ButtonStyle classes: {}\n",
        ClassNames(ButtonStyle::default())
    );
    println!("{}", Pretty(&dashboard));
}
