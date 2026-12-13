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
/* Compensate for the missing area of a quarter circle at each rounded end.
   Icons occupy one line box and sit concentrically inside the end cap. */
.bui-control.bui-pill {
  --height: var(--bui-height-md);
  --radius: max(calc(.5lh + .25rem), (max(var(--height), var(--bui-touch, 0px)) - 2px) / 2);
  --inset: calc(var(--radius) - .5lh);
  --edge: calc(1em + var(--radius) * (1 - pi / 4));
  border-radius: 9999px;
  padding: var(--inset) var(--edge);
}
.bui-pill.bui-sm { --height: var(--bui-height-sm); }
.bui-pill.bui-xs { --height: var(--bui-height-xs); }
.bui-pill.bui-lg { --height: var(--bui-height-lg); }
.bui-pill > svg { width: 1lh; height: 1lh; flex: none; }
.bui-pill:has(> svg:first-child) { padding-inline-start: var(--inset); }
.bui-pill:has(> svg:last-child:not(:first-child)) { padding-inline-end: var(--inset); }
@media (prefers-reduced-motion: no-preference) {
  .bui-switch::before { transition: background-position 180ms cubic-bezier(.2,.8,.2,1), background-color 150ms; }
  .bui-control.bui-pill:active:not(:disabled), .bui-toolbar button:active:not(:disabled) { scale: .95; }
  .bui-control.bui-pill, .bui-toolbar button { transition: scale 150ms ease-out, background-color 120ms ease; }
}
"#;
