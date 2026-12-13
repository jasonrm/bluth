pub const RULES: &str = r#"
main:has(> #gallery) { max-width: 108rem; padding-block: 2rem; }
.gallery-grid {
  display: grid;
  grid-template-columns: 10rem minmax(0, 1.12fr) minmax(0, 1fr);
  gap: clamp(1rem, 2.2vw, 2.5rem);
  align-items: start;
  padding-top: 1.5rem;
}
.gallery-rail, .gallery-code { position: sticky; top: 1.5rem; min-width: 0; }
.gallery-rail nav {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: .25rem;
  overflow: auto;
  max-height: calc(100dvh - 3rem);
}
.gallery-rail a { flex: none; }
#gallery a[aria-current=location] { background: var(--bui-secondary); color: var(--bui-primary); }
.gallery-toggle { display: none; }
.gallery-roomy { --bui-height-md: 3rem; --bui-height-sm: 2.5rem; }
.gallery-examples { min-width: 0; }
.gallery-example {
  display: flex;
  flex-direction: column;
  gap: .85rem;
  scroll-margin-top: 1.5rem;
  padding-block-end: 3rem;
}
.gallery-example:focus { outline: none; }
.gallery-example:last-child { min-height: calc(100dvh - 3rem); }
.gallery-code {
  max-height: calc(100dvh - var(--source-top, 1.5rem) - 1rem);
  background: #0c1216;
  color: #e9f2f4;
  border: 1px solid var(--bui-border);
  border-radius: var(--bui-radius-lg);
  height: calc(100dvh - 3rem);
  overflow: hidden;
  color-scheme: dark;
}
.gallery-file:not([hidden]) { display: flex; flex-direction: column; height: 100%; }
.gallery-file h2 { font: 500 .8125rem var(--bui-font-mono); color: #92efd5; }
.gallery-file header {
  --bui-fg: #e9f2f4;
  --bui-fg-muted: #b5c4c8;
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: .5rem;
  padding: .875rem 1rem;
  background: #151e23;
  border-bottom: 1px solid #303c42;
}
.gallery-file pre {
  overflow: auto;
  overscroll-behavior: contain;
  padding: 1rem;
  tab-size: 4;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  scrollbar-color: #53636a transparent;
}
.gallery-file pre:focus-visible { outline: 2px solid #78edd2; outline-offset: -2px; }
@media (max-width: 74rem) {
  .gallery-grid { grid-template-columns: minmax(0,1fr) minmax(0,.9fr); padding-top: 0; }
  .gallery-rail {
    grid-column: 1/-1;
    display: flex;
    align-items: center;
    top: 0;
    z-index: 40;
    padding: .5rem 0;
    border-bottom: 1px solid var(--bui-border);
    background: var(--bui-bg);
  }
  .gallery-rail nav { flex-direction: row; white-space: nowrap; max-height: none; padding: .25rem; }
  .gallery-example { scroll-margin-top: 5rem; }
  .gallery-code { top: 5rem; height: calc(100dvh - 6rem); }
}
@media (max-width: 55rem) {
  .gallery-grid { display: block; }
  .gallery-rail { margin-bottom: 1rem; }
  .gallery-rail nav { flex: 1; scrollbar-width: none; }
  .gallery-toggle { display: flex; padding-inline-start: .75rem; }
  .gallery-code { display: none; }
  .gallery-source-open .gallery-code {
    display: block;
    position: fixed;
    inset: auto .5rem .5rem;
    max-height: none;
    z-index: 42;
    height: 43dvh;
    box-shadow: 0 8px 28px #0005;
  }
  .gallery-source-open .gallery-example:last-child { padding-bottom: 45dvh; }
}
#playground .bui-toolbar { align-self: flex-start; max-width: 100%; }
.gallery-tool, .gallery-approve {
  color: var(--bui-fg);
  background: transparent;
  border: 1px solid transparent;
  cursor: pointer;
}
.gallery-tool {
  width: max(2.125rem, var(--bui-touch, 0px));
  height: max(2.125rem, var(--bui-touch, 0px));
  border-radius: var(--bui-radius-sm);
}
.gallery-tool:hover, .gallery-approve:hover { background: var(--bui-secondary); }
.gallery-tool[aria-pressed=true] {
  color: var(--bui-primary);
  background: var(--bui-selected);
}
.note-underline { text-decoration: underline; }
.note-strike { text-decoration: line-through; }
.note-underline.note-strike { text-decoration: underline line-through; }
.note-highlight { color: var(--bui-primary); background: var(--bui-selected); }
.gallery-approve {
  display: inline-flex;
  align-items: center;
  gap: .5em;
  align-self: start;
  font-size: .875rem;
  font-weight: 500;
  border-color: var(--bui-control-border);
}
.gallery-approve[aria-pressed=true] {
  color: var(--bui-primary-fg);
  background: var(--bui-primary);
  border-color: transparent;
}
/* Optical centering for the approval icon and its rounded end cap. */
.gallery-approve {
  --radius: max(calc(.5lh + .25rem), (max(var(--bui-height-md), var(--bui-touch, 0px)) - 2px) / 2);
  --inset: calc(var(--radius) - .5lh);
  border-radius: 9999px;
  padding: var(--inset) calc(1em + var(--radius) * (1 - pi / 4)) var(--inset) var(--inset);
}
.gallery-approve > svg { width: 1lh; height: 1lh; flex: none; }
.gallery-approve path { stroke-dasharray: 16; stroke-dashoffset: 16; }
.gallery-approve[aria-pressed=true] path { stroke-dashoffset: 0; }
@media (prefers-reduced-motion: no-preference) {
  .gallery-approve:active:not(:disabled), .gallery-tool:active:not(:disabled) { scale: .95; }
  .gallery-approve, .gallery-tool { transition: scale 150ms ease-out, background-color 120ms ease; }
  .gallery-approve path { transition: stroke-dashoffset 220ms ease-out; }
  .gallery-approve[aria-pressed=true] svg, #playground .punched > input:checked {
    animation: gallery-confirm .32s ease-out;
  }
  @keyframes gallery-confirm {
    0% { scale: .7; rotate: -20deg; }
    60% { scale: 1.15; rotate: 5deg; }
  }
}
"#;
