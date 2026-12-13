pub const TOKENS: &str = r#"
:root {
  color-scheme: dark;
  --bui-bg: #0c1216;
  --bui-surface: #151e23;
  --bui-surface-solid: #151e23;
  --bui-surface-muted: #10181d;
  --bui-border: #303c42;
  --bui-border-strong: #53636a;
  --bui-fg: #f1f6f6;
  --bui-fg-muted: #b5c4c8;
  --bui-fg-subtle: #97abb1;
  --bui-primary: #66e3c1;
  --bui-primary-fg: #072923;
  --bui-primary-hover: #92efd5;
  --bui-secondary: #26363d;
  --bui-secondary-fg: #e9f2f4;
  --bui-secondary-hover: #364950;
  --bui-ring: #78edd2;
  --bui-control-border: #80959c;
  --bui-selected: #173630;
  --bui-info-bg: rgba(8, 47, 73, 0.45);
  --bui-info-border: rgba(12, 74, 110, 0.75);
  --bui-info-fg: #bae6fd;
  --bui-success-bg: rgba(2, 44, 34, 0.5);
  --bui-success-border: rgba(6, 78, 59, 0.75);
  --bui-success-fg: #a7f3d0;
  --bui-warning-bg: rgba(69, 26, 3, 0.5);
  --bui-warning-border: rgba(120, 53, 15, 0.75);
  --bui-warning-fg: #fde68a;
  --bui-danger: #bd2539;
  --bui-danger-hover: #9e1930;
  --bui-danger-bg: rgba(69, 10, 10, 0.5);
  --bui-danger-border: rgba(127, 29, 29, 0.75);
  --bui-danger-fg: #fecaca;
  --bui-danger-contrast: #ffffff;
  --bui-height-xs: 1.75rem;
  --bui-height-sm: 2rem;
  --bui-height-md: 2.25rem;
  --bui-height-lg: 2.5rem;
  --bui-inset: 1.25rem;
  --bui-stack: 1rem;
  --bui-radius-sm: 0.375rem;
  --bui-radius-md: 0.5rem;
  --bui-radius-lg: 0.75rem;
  --bui-font-sans: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  --bui-font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

@media (max-width: 36rem) {
  :root { --bui-inset: 1rem; }
}
@media (pointer: coarse) {
  :root { --bui-touch: 2.75rem; }
}

:root[data-theme="light"] {
  color-scheme: light;
  --bui-bg: #f3f6f6;
  --bui-surface: #ffffff;
  --bui-surface-solid: #ffffff;
  --bui-surface-muted: #f7f9fa;
  --bui-border: #d8e1e3;
  --bui-border-strong: #a8babf;
  --bui-fg: #14252c;
  --bui-fg-muted: #465d65;
  --bui-fg-subtle: #536971;
  --bui-primary: #006c59;
  --bui-primary-fg: #ffffff;
  --bui-primary-hover: #005344;
  --bui-secondary: #e5edef;
  --bui-secondary-fg: #1c343c;
  --bui-secondary-hover: #d5e2e5;
  --bui-ring: #006856;
  --bui-control-border: #718389;
  --bui-selected: #e0f5ee;
  --bui-info-bg: #f0f9ff;
  --bui-info-border: #bae6fd;
  --bui-info-fg: #0369a1;
  --bui-success-bg: #ecfdf5;
  --bui-success-border: #a7f3d0;
  --bui-success-fg: #047857;
  --bui-warning-bg: #fffbeb;
  --bui-warning-border: #fde68a;
  --bui-warning-fg: #b45309;
  --bui-danger-bg: #fef2f2;
  --bui-danger-border: #fecaca;
  --bui-danger-fg: #b91c1c;
}

"#;

/// Named utilities keep theme references in one place without fixing their values at build time.
pub const UTILITIES: &[(&str, &str)] = &[
    (
        "border-bui-control",
        "[border-color:var(--bui-control-border)]",
    ),
    (
        "bui-xs",
        "[min-height:max(var(--bui-height-xs),var(--bui-touch,0px))]",
    ),
    (
        "bui-sm",
        "[min-height:max(var(--bui-height-sm),var(--bui-touch,0px))]",
    ),
    (
        "bui-md",
        "[min-height:max(var(--bui-height-md),var(--bui-touch,0px))]",
    ),
    (
        "bui-lg",
        "[min-height:max(var(--bui-height-lg),var(--bui-touch,0px))]",
    ),
    ("bui-inset", "[padding-inline:var(--bui-inset)]"),
    ("bui-stack", "[gap:var(--bui-stack)]"),
    ("bg-bui-bg", "[background:var(--bui-bg)]"),
    ("bg-bui-border", "[background:var(--bui-border)]"),
    ("bg-bui-danger", "[background:var(--bui-danger)]"),
    ("bg-bui-danger-bg", "[background:var(--bui-danger-bg)]"),
    ("bg-bui-info-bg", "[background:var(--bui-info-bg)]"),
    ("bg-bui-primary", "[background:var(--bui-primary)]"),
    ("bg-bui-secondary", "[background:var(--bui-secondary)]"),
    ("bg-bui-subtle", "[background:var(--bui-fg-subtle)]"),
    ("bg-bui-success-bg", "[background:var(--bui-success-bg)]"),
    ("bg-bui-surface", "[background:var(--bui-surface)]"),
    (
        "bg-bui-surface-muted",
        "[background:var(--bui-surface-muted)]",
    ),
    (
        "bg-bui-surface-solid",
        "[background:var(--bui-surface-solid)]",
    ),
    ("bg-bui-warning-bg", "[background:var(--bui-warning-bg)]"),
    ("border-bui", "[border-color:var(--bui-border)]"),
    (
        "border-bui-danger",
        "[border-color:var(--bui-danger-border)]",
    ),
    ("border-bui-info", "[border-color:var(--bui-info-border)]"),
    (
        "border-bui-strong",
        "[border-color:var(--bui-border-strong)]",
    ),
    (
        "border-bui-success",
        "[border-color:var(--bui-success-border)]",
    ),
    (
        "border-bui-warning",
        "[border-color:var(--bui-warning-border)]",
    ),
    (
        "bui-border-b",
        "[border-bottom:1px_solid_var(--bui-border)]",
    ),
    ("bui-border-t", "[border-top:1px_solid_var(--bui-border)]"),
    (
        "bui-button-transition",
        "[transition:background-color_120ms_ease,color_120ms_ease,border-color_120ms_ease]",
    ),
    (
        "bui-color-transition",
        "[transition:background-color_120ms_ease,color_120ms_ease]",
    ),
    (
        "bui-control",
        "m-0 [font-family:inherit] [line-height:1.25] box-border",
    ),
    (
        "bui-focus-visible-bg-danger",
        "[&:not(:disabled)]:focus-visible:[background:var(--bui-danger-bg)]",
    ),
    (
        "bui-focus-visible-bg-secondary",
        "[&:not(:disabled)]:focus-visible:[background:var(--bui-secondary)]",
    ),
    (
        "bui-hover-bg-danger",
        "[&:not(:disabled)]:hover:[background:var(--bui-danger-bg)]",
    ),
    (
        "bui-hover-danger",
        "[&:not(:disabled)]:hover:[background:var(--bui-danger-hover)]",
    ),
    (
        "bui-hover-primary",
        "[&:not(:disabled)]:hover:[background:var(--bui-primary-hover)]",
    ),
    (
        "bui-hover-bg-secondary",
        "[&:not(:disabled)]:hover:[background:var(--bui-secondary)]",
    ),
    (
        "bui-hover-secondary",
        "[&:not(:disabled)]:hover:[background:var(--bui-secondary-hover)]",
    ),
    (
        "bui-hover-border-strong",
        "[&:not(:disabled)]:hover:[border-color:var(--bui-border-strong)]",
    ),
    (
        "bui-hover-border-danger",
        "[&:not(:disabled)]:hover:[border-color:var(--bui-danger)]",
    ),
    (
        "bui-hover-text-fg",
        "[&:not(:disabled)]:hover:[color:var(--bui-fg)]",
    ),
    (
        "bui-input-transition",
        "[transition:border-color_120ms_ease,box-shadow_120ms_ease]",
    ),
    (
        "bui-link-transition",
        "[transition:color_120ms_ease,text-decoration-color_120ms_ease]",
    ),
    ("font-bui-mono", "[font-family:var(--bui-font-mono)]"),
    ("rounded-bui-lg", "[border-radius:var(--bui-radius-lg)]"),
    ("rounded-bui-md", "[border-radius:var(--bui-radius-md)]"),
    ("rounded-bui-sm", "[border-radius:var(--bui-radius-sm)]"),
    ("text-bui-compact", "text-[0.8125rem]"),
    ("text-bui-danger-fg", "[color:var(--bui-danger-fg)]"),
    ("text-bui-fg", "[color:var(--bui-fg)]"),
    ("text-bui-info-fg", "[color:var(--bui-info-fg)]"),
    ("text-bui-muted", "[color:var(--bui-fg-muted)]"),
    ("text-bui-primary-fg", "[color:var(--bui-primary-fg)]"),
    ("text-bui-secondary-fg", "[color:var(--bui-secondary-fg)]"),
    ("text-bui-sm", "text-[0.875rem]"),
    ("text-bui-subtle", "[color:var(--bui-fg-subtle)]"),
    ("text-bui-success-fg", "[color:var(--bui-success-fg)]"),
    ("text-bui-warning-fg", "[color:var(--bui-warning-fg)]"),
    ("text-bui-xs", "text-[0.8125rem]"),
    ("text-bui-xxs", "text-[0.75rem]"),
];

pub const SHARED: &str = r#"
.bui-focus:focus-visible, :where(.bui-checkbox > input):focus-visible {
  outline: 2px solid var(--bui-ring);
  outline-offset: var(--bui-focus-offset, 2px);
}
@keyframes bui-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}
.bui-pulse { animation: bui-pulse 1.5s cubic-bezier(0.4, 0, 0.6, 1) infinite; }
@media (prefers-reduced-motion: reduce) {
  .bui-pulse { animation: none; }
  .bui-button-transition, .bui-color-transition, .bui-input-transition, .bui-link-transition {
    transition: none;
  }
}
"#;
