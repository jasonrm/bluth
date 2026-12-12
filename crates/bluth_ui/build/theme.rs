pub const TOKENS: &str = r#"
:root {
  color-scheme: dark;
  --bui-bg: #09090b;
  --bui-surface: rgba(24, 24, 27, 0.65);
  --bui-surface-solid: #111114;
  --bui-surface-muted: rgba(9, 9, 11, 0.55);
  --bui-border: #27272a;
  --bui-border-strong: #3f3f46;
  --bui-fg: #fafafa;
  --bui-fg-muted: #a1a1aa;
  --bui-fg-subtle: #71717a;
  --bui-primary: #fafafa;
  --bui-primary-fg: #18181b;
  --bui-primary-hover: #e4e4e7;
  --bui-secondary: #27272a;
  --bui-secondary-fg: #f4f4f5;
  --bui-secondary-hover: #3f3f46;
  --bui-ring: #d4d4d8;
  --bui-info-bg: rgba(8, 47, 73, 0.45);
  --bui-info-border: rgba(12, 74, 110, 0.75);
  --bui-info-fg: #bae6fd;
  --bui-success-bg: rgba(2, 44, 34, 0.5);
  --bui-success-border: rgba(6, 78, 59, 0.75);
  --bui-success-fg: #a7f3d0;
  --bui-warning-bg: rgba(69, 26, 3, 0.5);
  --bui-warning-border: rgba(120, 53, 15, 0.75);
  --bui-warning-fg: #fde68a;
  --bui-danger: rgba(220, 38, 38, 0.92);
  --bui-danger-hover: #ef4444;
  --bui-danger-bg: rgba(69, 10, 10, 0.5);
  --bui-danger-border: rgba(127, 29, 29, 0.75);
  --bui-danger-fg: #fecaca;
  --bui-radius-sm: 0.375rem;
  --bui-radius-md: 0.5rem;
  --bui-radius-lg: 0.75rem;
  --bui-font-sans: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  --bui-font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

:root[data-theme="light"] {
  color-scheme: light;
  --bui-bg: #ffffff;
  --bui-surface: #ffffff;
  --bui-surface-solid: #ffffff;
  --bui-surface-muted: #f4f4f5;
  --bui-border: #e4e4e7;
  --bui-border-strong: #d4d4d8;
  --bui-fg: #09090b;
  --bui-fg-muted: #52525b;
  --bui-fg-subtle: #71717a;
  --bui-primary: #18181b;
  --bui-primary-fg: #fafafa;
  --bui-primary-hover: #27272a;
  --bui-secondary: #f4f4f5;
  --bui-secondary-fg: #18181b;
  --bui-secondary-hover: #e4e4e7;
  --bui-ring: #18181b;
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
        "[&:not(.pointer-events-none)]:focus-visible:[background:var(--bui-danger-bg)]",
    ),
    (
        "bui-focus-visible-bg-secondary",
        "[&:not(.pointer-events-none)]:focus-visible:[background:var(--bui-secondary)]",
    ),
    (
        "bui-focus-visible-outline-none",
        "[&:not(.pointer-events-none)]:focus-visible:[outline:none]",
    ),
    (
        "bui-hover-bg-danger",
        "[&:not(.pointer-events-none)]:hover:[background:var(--bui-danger-bg)]",
    ),
    (
        "bui-hover-danger",
        "[&:not(.pointer-events-none)]:hover:[background:var(--bui-danger-hover)]",
    ),
    (
        "bui-hover-primary",
        "[&:not(.pointer-events-none)]:hover:[background:var(--bui-primary-hover)]",
    ),
    (
        "bui-hover-bg-secondary",
        "[&:not(.pointer-events-none)]:hover:[background:var(--bui-secondary)]",
    ),
    (
        "bui-hover-secondary",
        "[&:not(.pointer-events-none)]:hover:[background:var(--bui-secondary-hover)]",
    ),
    (
        "bui-hover-border-strong",
        "[&:not(.pointer-events-none)]:hover:[border-color:var(--bui-border-strong)]",
    ),
    (
        "bui-hover-border-danger",
        "[&:not(.pointer-events-none)]:hover:[border-color:var(--bui-danger)]",
    ),
    (
        "bui-hover-outline-none",
        "[&:not(.pointer-events-none)]:hover:[outline:none]",
    ),
    (
        "bui-hover-text-fg",
        "[&:not(.pointer-events-none)]:hover:[color:var(--bui-fg)]",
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
    ("text-bui-xs", "text-[0.75rem]"),
    ("text-bui-xxs", "text-[0.6875rem]"),
];

pub const SHARED: &str = r#"
.bui-focus:focus-visible {
  outline: none;
  box-shadow: 0 0 0 1px var(--bui-ring);
}
@keyframes bui-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}
.bui-pulse { animation: bui-pulse 1.5s cubic-bezier(0.4, 0, 0.6, 1) infinite; }
@media (prefers-reduced-motion: reduce) { .bui-pulse { animation: none; } }
"#;
