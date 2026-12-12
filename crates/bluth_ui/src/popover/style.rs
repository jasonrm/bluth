pub const RULES: &str = r#"
.bui-panel {
  max-width: calc(100vw - 2rem);
  max-height: min(24rem, 50vh);
  max-height: min(24rem, 50dvh);
}
@supports (anchor-scope: --bui-trigger) and (position-try-fallbacks: flip-inline) {
  .bui-popover { anchor-scope: --bui-trigger; }
  .bui-popover > button { anchor-name: --bui-trigger; }
  .bui-popover > .bui-panel {
    position: fixed;
    position-anchor: --bui-trigger;
    top: anchor(bottom);
    margin-block: 0.375rem;
    position-try-fallbacks: flip-inline, flip-block, flip-block flip-inline;
  }
  .bui-panel.left-0 { left: anchor(left); }
  .bui-panel.right-0 { right: anchor(right); }
}
"#;
