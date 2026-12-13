pub const RULES: &str = r#"
button.bui-control[aria-busy="true"] { opacity: 0.6; cursor: progress; }
.bui-switch::before {
  content: "";
  width: 1.75rem;
  height: 1rem;
  border-radius: 9999px;
  background:
    radial-gradient(circle, var(--bui-surface-solid) .32rem, transparent .35rem)
      left center / 1rem 1rem no-repeat var(--bui-control-border);
}
.bui-switch[aria-checked="true"]::before {
  background-color: var(--bui-primary);
  background-image: radial-gradient(circle, var(--bui-primary-fg) .32rem, transparent .35rem);
  background-position-x: right;
}
@media (prefers-reduced-motion: no-preference) {
  .bui-switch::before { transition: background-position 180ms cubic-bezier(.2,.8,.2,1), background-color 150ms; }
}
"#;
