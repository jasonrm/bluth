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
.bui-dialog[open] { display: flex; }
.bui-dialog::backdrop { background: rgba(0,0,0,0.65); backdrop-filter: blur(4px); }
"#;
