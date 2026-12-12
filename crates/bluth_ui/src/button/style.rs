pub const RULES: &str = r#"
button.bui-control[aria-busy="true"] { opacity: 0.6; cursor: progress; }
.bui-switch::before {
  content: "";
  width: 1.75rem;
  height: 1rem;
  border-radius: 9999px;
  background:
    radial-gradient(circle at 0.5rem center, var(--bui-surface-solid) 0.32rem, transparent 0.35rem),
    var(--bui-control-border);
}
.bui-switch[aria-checked="true"]::before {
  background:
    radial-gradient(circle at 1.25rem center, var(--bui-primary-fg) 0.32rem, transparent 0.35rem),
    var(--bui-primary);
}
"#;
