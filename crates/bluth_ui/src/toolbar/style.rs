pub const RULES: &str = r#"
.bui-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  flex-wrap: balance;
  gap: .75rem 1.25rem;
  column-rule: 1px solid var(--bui-control-border);
  column-rule-inset: .25rem;
  row-rule: 1px dashed var(--bui-border);
  padding: .5rem;
  border: 1px solid var(--bui-border);
  border-radius: var(--bui-radius-md);
  background: var(--bui-surface);
}
/* Leading rules fall outside the padding at the start of each flex line. */
@supports not (row-rule: 1px solid) {
  .bui-toolbar { overflow-x: clip; }
  .bui-toolbar > * + * { position: relative; }
  .bui-toolbar > * + *::before {
    content: "";
    position: absolute;
    inset-block: .25rem;
    inset-inline-start: -.625rem;
    border-inline-start: 1px solid var(--bui-control-border);
  }
}
.bui-hint { position: relative; display: inline-flex; }
.bui-hint > [role=tooltip] {
  position: absolute;
  pointer-events: none;
  width: max-content;
  max-width: min(18rem, 90vw);
  z-index: 60;
  left: 50%;
  bottom: calc(100% + .375rem);
  translate: -50% 0;
  border-radius: var(--bui-radius-sm);
  padding: .25rem .55rem;
  background: var(--bui-fg);
  color: var(--bui-bg);
  font: 500 .8125rem/1.4 var(--bui-font-sans);
  opacity: 0;
  visibility: hidden;
}
@media (hover: hover) {
  .bui-hint:hover:not(:has(:focus-visible)):not([data-dismissed]) > [role=tooltip] {
    position: fixed;
    left: var(--tip-x);
    top: var(--tip-y);
    bottom: auto;
    visibility: visible;
    opacity: 1;
    transition: opacity 500ms steps(1, end);
  }
  .bui-toolbar[data-warm] .bui-hint:hover > [role=tooltip] { transition-duration: 0ms; }
}
.bui-hint:not([data-dismissed]):has(:focus-visible) > [role=tooltip] {
  opacity: 1;
  visibility: visible;
  transition-duration: 0ms;
}
"#;
