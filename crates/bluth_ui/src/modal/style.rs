pub const RULES: &str = r#"
.bui-dialog {
  margin: 0;
  padding: 0;
  border: 0;
  background: transparent;
  width: 100%;
  height: 100%;
  max-width: none;
  max-height: none;
}
@supports not (height: 100dvh) { .bui-modal { max-height: calc(100vh - 2rem); } }
.bui-modal:has(> .bui-confirmation, > form > .bui-confirmation) { max-width: 26rem; }
.bui-dialog[open] { display: flex; }
html:has(.bui-dialog[open]) { overflow: hidden; }
.bui-dialog::backdrop { background: rgba(0,0,0,0.65); backdrop-filter: blur(4px); }
"#;
