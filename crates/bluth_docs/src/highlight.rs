use std::fmt;

use bluth::Html;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Comment,
    Keyword,
    String,
    Number,
    Constant,
    Type,
    Function,
    Macro,
    Attribute,
    Lifetime,
    Tag,
    Punctuation,
}

impl TokenKind {
    pub const fn class(self) -> Option<&'static str> {
        match self {
            Self::Plain => None,
            Self::Comment => Some("text-gray-500 italic"),
            Self::Keyword => Some("text-purple-400"),
            Self::String => Some("text-emerald-300"),
            Self::Number | Self::Constant => Some("text-orange-300"),
            Self::Type => Some("text-sky-300"),
            Self::Function => Some("text-blue-400"),
            Self::Macro => Some("text-cyan-300"),
            Self::Attribute => Some("text-amber-300"),
            Self::Lifetime => Some("text-pink-300"),
            Self::Tag => Some("text-rose-400"),
            Self::Punctuation => Some("text-gray-400"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Token<'a> {
    kind: TokenKind,
    text: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RustCode<S>(pub S);

impl<S: AsRef<str>> Html for RustCode<S> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tokens(RustTokens::new(self.0.as_ref()), f)
    }

    fn size_hint(&self) -> usize {
        self.0.as_ref().len()
    }
}

impl<S: AsRef<str>> fmt::Display for RustCode<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HtmlCode<S>(pub S);

impl<S: AsRef<str>> Html for HtmlCode<S> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tokens(HtmlTokens::new(self.0.as_ref()), f)
    }

    fn size_hint(&self) -> usize {
        self.0.as_ref().len()
    }
}

impl<S: AsRef<str>> fmt::Display for HtmlCode<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

fn write_tokens<'a, I>(tokens: I, f: &mut fmt::Formatter<'_>) -> fmt::Result
where
    I: Iterator<Item = Token<'a>>,
{
    let mut open_kind: Option<TokenKind> = None;
    for token in tokens {
        if token.text.is_empty() {
            continue;
        }
        if open_kind != Some(token.kind) {
            if open_kind.is_some_and(|kind| kind.class().is_some()) {
                f.write_str("</span>")?;
            }
            if let Some(class) = token.kind.class() {
                write!(f, "<span class=\"{class}\">")?;
            }
            open_kind = Some(token.kind);
        }
        token.text.write_html(f)?;
    }
    if open_kind.is_some_and(|kind| kind.class().is_some()) {
        f.write_str("</span>")?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Rust lexer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingAttr {
    None,
    OpenBracket,
    Name,
}

struct RustTokens<'a> {
    source: &'a str,
    pos: usize,
    pending_attr: PendingAttr,
}

impl<'a> RustTokens<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0,
            pending_attr: PendingAttr::None,
        }
    }

    fn take(&mut self, len: usize, kind: TokenKind) -> Token<'a> {
        let start = self.pos;
        self.pos += len;
        Token {
            kind,
            text: &self.source[start..self.pos],
        }
    }
}

impl<'a> Iterator for RustTokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let rest = &self.source[self.pos..];
        let first = rest.chars().next()?;

        if first.is_whitespace() {
            let len = take_while_len(rest, char::is_whitespace);
            return Some(self.take(len, TokenKind::Plain));
        }

        if rest.starts_with("//") {
            let len = rest.find('\n').unwrap_or(rest.len());
            return Some(self.take(len, TokenKind::Comment));
        }

        if rest.starts_with("/*") {
            let len = block_comment_len(rest);
            return Some(self.take(len, TokenKind::Comment));
        }

        if let Some(len) = raw_string_len(rest) {
            self.pending_attr = PendingAttr::None;
            return Some(self.take(len, TokenKind::String));
        }

        if rest.starts_with("b\"") || rest.starts_with("c\"") {
            self.pending_attr = PendingAttr::None;
            let len = 1 + quoted_string_len(&rest[1..]);
            return Some(self.take(len, TokenKind::String));
        }

        if first == '"' {
            self.pending_attr = PendingAttr::None;
            let len = quoted_string_len(rest);
            return Some(self.take(len, TokenKind::String));
        }

        if rest.starts_with("b'")
            && let Some(len) = char_literal_len(&rest[1..])
        {
            self.pending_attr = PendingAttr::None;
            return Some(self.take(1 + len, TokenKind::String));
        }

        if first == '\'' {
            self.pending_attr = PendingAttr::None;
            if let Some(len) = char_literal_len(rest) {
                return Some(self.take(len, TokenKind::String));
            }
            if let Some(len) = lifetime_len(rest) {
                return Some(self.take(len, TokenKind::Lifetime));
            }
            return Some(self.take(1, TokenKind::Punctuation));
        }

        if rest.starts_with("#![") {
            self.pending_attr = PendingAttr::OpenBracket;
            return Some(self.take(2, TokenKind::Attribute));
        }

        if rest.starts_with("#[") {
            self.pending_attr = PendingAttr::OpenBracket;
            return Some(self.take(1, TokenKind::Attribute));
        }

        if first == '[' && self.pending_attr == PendingAttr::OpenBracket {
            self.pending_attr = PendingAttr::Name;
            return Some(self.take(1, TokenKind::Punctuation));
        }

        if first.is_ascii_digit() {
            self.pending_attr = PendingAttr::None;
            let len = number_len(rest);
            return Some(self.take(len, TokenKind::Number));
        }

        if rest.starts_with("r#")
            && rest[2..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_alphabetic() || ch == '_')
        {
            self.pending_attr = PendingAttr::None;
            let ident_len = take_while_len(&rest[2..], |ch| ch.is_alphanumeric() || ch == '_');
            return Some(self.take(2 + ident_len, TokenKind::Plain));
        }

        if first.is_alphabetic() || first == '_' {
            let ident_len = take_while_len(rest, |ch| ch.is_alphanumeric() || ch == '_');
            let ident = &rest[..ident_len];
            let after = &rest[ident_len..];

            if self.pending_attr == PendingAttr::Name {
                self.pending_attr = if after.starts_with("::") {
                    PendingAttr::OpenBracket
                } else {
                    PendingAttr::None
                };
                return Some(self.take(ident_len, TokenKind::Attribute));
            }

            if is_rust_keyword(ident) {
                return Some(self.take(ident_len, TokenKind::Keyword));
            }

            if ident == "true" || ident == "false" {
                return Some(self.take(ident_len, TokenKind::Number));
            }

            if after.starts_with('!') && !after.starts_with("!=") {
                return Some(self.take(ident_len + 1, TokenKind::Macro));
            }

            if is_rust_primitive(ident) || ident == "Self" {
                return Some(self.take(ident_len, TokenKind::Type));
            }

            if is_screaming_constant(ident) {
                return Some(self.take(ident_len, TokenKind::Constant));
            }

            if ident.as_bytes()[0].is_ascii_uppercase() {
                return Some(self.take(ident_len, TokenKind::Type));
            }

            if after.starts_with('(') || after.starts_with("::<") {
                return Some(self.take(ident_len, TokenKind::Function));
            }

            return Some(self.take(ident_len, TokenKind::Plain));
        }

        if rest.starts_with("::") && self.pending_attr == PendingAttr::OpenBracket {
            self.pending_attr = PendingAttr::Name;
            return Some(self.take(2, TokenKind::Punctuation));
        }

        self.pending_attr = PendingAttr::None;

        if let Some(op_len) = rust_multi_punct_len(rest) {
            return Some(self.take(op_len, TokenKind::Punctuation));
        }

        if first.is_ascii_punctuation() {
            return Some(self.take(1, TokenKind::Punctuation));
        }

        Some(self.take(first.len_utf8(), TokenKind::Plain))
    }
}

fn take_while_len(s: &str, mut pred: impl FnMut(char) -> bool) -> usize {
    let mut len = 0;
    for ch in s.chars() {
        if pred(ch) {
            len += ch.len_utf8();
        } else {
            break;
        }
    }
    len
}

fn block_comment_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 2;
    let mut depth: usize = 1;
    while i < bytes.len() && depth > 0 {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}

fn raw_string_len(rest: &str) -> Option<usize> {
    let prefix_len = if rest.starts_with("br") || rest.starts_with("cr") {
        2
    } else if rest.starts_with('r') {
        1
    } else {
        return None;
    };

    let bytes = rest.as_bytes();
    let mut i = prefix_len;
    while i < bytes.len() && bytes[i] == b'#' {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'"' {
        return None;
    }

    let hashes = i - prefix_len;
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut matched = 0;
            while matched < hashes && i + 1 + matched < bytes.len() && bytes[i + 1 + matched] == b'#'
            {
                matched += 1;
            }
            if matched == hashes {
                return Some(i + 1 + hashes);
            }
        }
        i += 1;
    }
    Some(bytes.len())
}

fn quoted_string_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let escaped_len = rest[i + 1..].chars().next().map_or(0, char::len_utf8);
            i += 1 + escaped_len;
            continue;
        }
        if bytes[i] == b'"' {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

fn char_literal_len(rest: &str) -> Option<usize> {
    let after = rest.strip_prefix('\'')?;
    if let Some(escaped) = after.strip_prefix('\\') {
        let mut consumed = 2; // '\'' + '\\'
        let mut chars = escaped.chars();
        let next = chars.next()?;
        consumed += next.len_utf8();
        match next {
            'x' => {
                for _ in 0..2 {
                    let h = chars.next()?;
                    if !h.is_ascii_hexdigit() {
                        return None;
                    }
                    consumed += 1;
                }
            }
            'u' => {
                if chars.next() != Some('{') {
                    return None;
                }
                consumed += 1;
                loop {
                    let c = chars.next()?;
                    consumed += c.len_utf8();
                    if c == '}' {
                        break;
                    }
                    if !c.is_ascii_hexdigit() && c != '_' {
                        return None;
                    }
                }
            }
            _ => {}
        }
        if rest.as_bytes().get(consumed) == Some(&b'\'') {
            return Some(consumed + 1);
        }
        return None;
    }

    let ch = after.chars().next()?;
    if ch == '\'' || ch == '\n' || ch == '\r' {
        return None;
    }
    let end = 1 + ch.len_utf8();
    if rest.as_bytes().get(end) == Some(&b'\'') {
        Some(end + 1)
    } else {
        None
    }
}

fn lifetime_len(rest: &str) -> Option<usize> {
    let after = rest.strip_prefix('\'')?;
    let first = after.chars().next()?;
    if !first.is_alphabetic() && first != '_' {
        return None;
    }
    let ident_len = take_while_len(after, |ch| ch.is_alphanumeric() || ch == '_');
    Some(1 + ident_len)
}

fn number_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 0;

    if bytes.len() >= 2 && bytes[0] == b'0' && matches!(bytes[1], b'x' | b'X' | b'b' | b'B' | b'o' | b'O') {
        let radix = bytes[1];
        i = 2;
        while i < bytes.len() {
            let valid = match radix {
                b'x' | b'X' => bytes[i].is_ascii_hexdigit() || bytes[i] == b'_',
                b'b' | b'B' => matches!(bytes[i], b'0' | b'1' | b'_'),
                _ => matches!(bytes[i], b'0'..=b'7' | b'_'),
            };
            if valid {
                i += 1;
            } else {
                break;
            }
        }
    } else {
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
        if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
        }
        if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
            let mut exp = i + 1;
            if exp < bytes.len() && matches!(bytes[exp], b'+' | b'-') {
                exp += 1;
            }
            if exp < bytes.len() && bytes[exp].is_ascii_digit() {
                i = exp;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
            }
        }
    }

    if i < bytes.len() && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
        let mut suf = i;
        while suf < bytes.len() && (bytes[suf].is_ascii_alphanumeric() || bytes[suf] == b'_') {
            suf += 1;
        }
        let suffix = rest[i..suf].trim_start_matches('_');
        if is_rust_numeric_suffix(suffix) {
            i = suf;
        }
    }

    i
}

fn is_rust_numeric_suffix(s: &str) -> bool {
    matches!(
        s,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
    )
}

fn is_rust_keyword(ident: &str) -> bool {
    matches!(
        ident,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

fn is_rust_primitive(ident: &str) -> bool {
    matches!(
        ident,
        "bool"
            | "char"
            | "str"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
    )
}

fn is_screaming_constant(ident: &str) -> bool {
    ident.len() >= 2
        && ident.as_bytes()[0].is_ascii_uppercase()
        && ident
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

fn rust_multi_punct_len(rest: &str) -> Option<usize> {
    if rest.starts_with("..=") {
        return Some(3);
    }
    const TWO: &[&str] = &["::", "->", "=>", "..", "&&", "||", "==", "!=", "<=", ">="];
    for op in TWO {
        if rest.starts_with(op) {
            return Some(2);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// HTML lexer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HtmlState {
    Text,
    TagName,
    TagAttrs,
    AfterEq,
}

struct HtmlTokens<'a> {
    source: &'a str,
    pos: usize,
    state: HtmlState,
}

impl<'a> HtmlTokens<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0,
            state: HtmlState::Text,
        }
    }

    fn take(&mut self, len: usize, kind: TokenKind) -> Token<'a> {
        let start = self.pos;
        self.pos += len;
        Token {
            kind,
            text: &self.source[start..self.pos],
        }
    }
}

impl<'a> Iterator for HtmlTokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let rest = &self.source[self.pos..];
            let first = rest.chars().next()?;

            match self.state {
                HtmlState::Text => {
                    if rest.starts_with("<!--") {
                        let len = rest
                            .find("-->")
                            .map_or(rest.len(), |end| end + 3);
                        return Some(self.take(len, TokenKind::Comment));
                    }

                    if rest.starts_with("<!") {
                        let len = rest.find('>').map_or(rest.len(), |end| end + 1);
                        return Some(self.take(len, TokenKind::Keyword));
                    }

                    if rest.starts_with("</")
                        && rest.as_bytes().get(2).is_some_and(u8::is_ascii_alphabetic)
                    {
                        self.state = HtmlState::TagName;
                        return Some(self.take(2, TokenKind::Punctuation));
                    }

                    if first == '<' && rest.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) {
                        self.state = HtmlState::TagName;
                        return Some(self.take(1, TokenKind::Punctuation));
                    }

                    if first == '&'
                        && let Some(len) = html_entity_len(rest)
                    {
                        return Some(self.take(len, TokenKind::Constant));
                    }

                    let mut len = first.len_utf8();
                    let bytes = rest.as_bytes();
                    while len < bytes.len() && bytes[len] != b'<' && bytes[len] != b'&' {
                        len += 1;
                    }
                    return Some(self.take(len, TokenKind::Plain));
                }

                HtmlState::TagName => {
                    let len = take_while_len(rest, |ch| {
                        ch.is_ascii_alphanumeric() || matches!(ch, '-' | ':' | '_')
                    });
                    self.state = HtmlState::TagAttrs;
                    if len > 0 {
                        return Some(self.take(len, TokenKind::Tag));
                    }
                }

                HtmlState::TagAttrs => {
                    if first.is_whitespace() {
                        let len = take_while_len(rest, char::is_whitespace);
                        return Some(self.take(len, TokenKind::Plain));
                    }

                    if rest.starts_with("/>") {
                        self.state = HtmlState::Text;
                        return Some(self.take(2, TokenKind::Punctuation));
                    }

                    if first == '>' {
                        self.state = HtmlState::Text;
                        return Some(self.take(1, TokenKind::Punctuation));
                    }

                    if first == '=' {
                        self.state = HtmlState::AfterEq;
                        return Some(self.take(1, TokenKind::Punctuation));
                    }

                    let len = take_while_len(rest, |ch| {
                        !ch.is_whitespace() && !matches!(ch, '=' | '>' | '/')
                    });
                    if len > 0 {
                        return Some(self.take(len, TokenKind::Attribute));
                    }
                    return Some(self.take(first.len_utf8(), TokenKind::Punctuation));
                }

                HtmlState::AfterEq => {
                    if first.is_whitespace() {
                        let len = take_while_len(rest, char::is_whitespace);
                        return Some(self.take(len, TokenKind::Plain));
                    }

                    if first == '"' || first == '\'' {
                        let len = rest[1..]
                            .find(first)
                            .map_or(rest.len(), |end| end + 2);
                        self.state = HtmlState::TagAttrs;
                        return Some(self.take(len, TokenKind::String));
                    }

                    if rest.starts_with("/>") {
                        self.state = HtmlState::Text;
                        return Some(self.take(2, TokenKind::Punctuation));
                    }

                    if first == '>' {
                        self.state = HtmlState::Text;
                        return Some(self.take(1, TokenKind::Punctuation));
                    }

                    let len = take_while_len(rest, |ch| !ch.is_whitespace() && ch != '>');
                    self.state = HtmlState::TagAttrs;
                    return Some(self.take(len.max(first.len_utf8()), TokenKind::String));
                }
            }
        }
    }
}

fn html_entity_len(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    if bytes.first() != Some(&b'&') {
        return None;
    }
    let semi = bytes.iter().take(16).position(|&b| b == b';')?;
    let body = &bytes[1..semi];
    if body.is_empty() {
        return None;
    }
    let valid = if let Some(num) = body.strip_prefix(b"#") {
        if let Some(hex) = num.strip_prefix(b"x").or_else(|| num.strip_prefix(b"X")) {
            !hex.is_empty() && hex.iter().all(u8::is_ascii_hexdigit)
        } else {
            !num.is_empty() && num.iter().all(u8::is_ascii_digit)
        }
    } else {
        body.iter().all(u8::is_ascii_alphanumeric)
    };

    valid.then_some(semi + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Asset;

    fn strip_tags_and_unescape(html: &str) -> String {
        let mut out = String::new();
        let mut in_tag = false;
        for ch in html.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => out.push(ch),
                _ => {}
            }
        }
        out.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
    }

    #[test]
    fn rust_highlighter_classifies_attributes_keywords_types_lifetimes_macros_and_strings() {
        let src = r#"#[derive(Element)]
#[el(div, id = format!("release-{}", id))]
pub struct ReleaseCard<'a> {
    pub note: &'static str, // auto-escaped
    pub count: u32,
}"#;
        let html = RustCode(src).to_string();
        assert!(html.contains(r#"<span class="text-amber-300">#</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">derive</span>"#));
        assert!(html.contains(r#"<span class="text-sky-300">Element</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">el</span>"#));
        assert!(html.contains(r#"<span class="text-cyan-300">format!</span>"#));
        assert!(html.contains(r#"<span class="text-emerald-300">"release-{}"</span>"#));
        assert!(html.contains(r#"<span class="text-purple-400">pub</span>"#));
        assert!(html.contains(r#"<span class="text-purple-400">struct</span>"#));
        assert!(html.contains(r#"<span class="text-sky-300">ReleaseCard</span>"#));
        assert!(html.contains(r#"<span class="text-pink-300">'a</span>"#));
        assert!(html.contains(r#"<span class="text-pink-300">'static</span>"#));
        assert!(html.contains(r#"<span class="text-sky-300">str</span>"#));
        assert!(html.contains(r#"<span class="text-gray-500 italic">// auto-escaped</span>"#));
        assert!(html.contains(r#"<span class="text-sky-300">u32</span>"#));
        assert_eq!(strip_tags_and_unescape(&html), src);
    }

    #[test]
    fn rust_highlighter_distinguishes_chars_lifetimes_numbers_ranges_macros_and_raw_strings() {
        let src = r##"let r = 0..10;
let f = 0.42_f64;
let x = 1.to_string();
let c = '\n';
let b = b'a';
let s = r#"raw "quoted""#;
let ok = x != "no" && true;
/* nested /* block */ comment */
#[diagnostic::on_unimplemented]
const PATTERN: &str = "/releases/{org}";"##;

        let html = RustCode(src).to_string();
        assert!(html.contains(r#"<span class="text-orange-300">0</span><span class="text-gray-400">..</span><span class="text-orange-300">10</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">0.42_f64</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">1</span><span class="text-gray-400">.</span><span class="text-blue-400">to_string</span>"#));
        assert!(html.contains(r#"<span class="text-emerald-300">'\n'</span>"#));
        assert!(html.contains(r#"<span class="text-emerald-300">b'a'</span>"#));
        assert!(html.contains(r##"<span class="text-emerald-300">r#"raw "quoted""#</span>"##));
        assert!(html.contains(r#"<span class="text-gray-400">!=</span>"#));
        assert!(html.contains(r#"<span class="text-gray-400">&amp;&amp;</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">true</span>"#));
        assert!(html.contains(r#"<span class="text-gray-500 italic">/* nested /* block */ comment */</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">diagnostic</span><span class="text-gray-400">::</span><span class="text-amber-300">on_unimplemented</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">PATTERN</span>"#));
        assert_eq!(strip_tags_and_unescape(&html), src);
    }

    #[test]
    fn html_highlighter_classifies_doctype_tags_attrs_values_entities_and_comments() {
        let src = r#"<!doctype html>
<div id="release-51" data-on:click__prevent="@post('/go')" open>
  <!-- trusted comment -->
  <svg viewBox="0 0 120 36"><path d="M0 0" /></svg>
  <p>Auto-escaped: &lt;script&gt;alert(1)&lt;/script&gt; &amp; notes & diff</p>
</div>"#;

        let html = HtmlCode(src).to_string();
        assert!(html.contains(r#"<span class="text-purple-400">&lt;!doctype html&gt;</span>"#));
        assert!(html.contains(r#"<span class="text-gray-400">&lt;</span><span class="text-rose-400">div</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">id</span><span class="text-gray-400">=</span><span class="text-emerald-300">"release-51"</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">data-on:click__prevent</span><span class="text-gray-400">=</span><span class="text-emerald-300">"@post('/go')"</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">open</span><span class="text-gray-400">&gt;</span>"#));
        assert!(html.contains(r#"<span class="text-gray-500 italic">&lt;!-- trusted comment --&gt;</span>"#));
        assert!(html.contains(r#"<span class="text-rose-400">svg</span>"#));
        assert!(html.contains(r#"<span class="text-amber-300">viewBox</span>"#));
        assert!(html.contains(r#"<span class="text-gray-400">/&gt;&lt;/</span><span class="text-rose-400">svg</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">&amp;lt;</span>script<span class="text-orange-300">&amp;gt;</span>"#));
        assert!(html.contains(r#"<span class="text-orange-300">&amp;amp;</span> notes &amp; diff"#));
        assert!(!html.contains("<script>"));
        assert_eq!(strip_tags_and_unescape(&html), src);
    }

    #[test]
    fn highlighters_handle_utf8_and_unclosed_constructs_losslessly() {
        let weird_rust = "let s = \"unclosed \\→ arrow; /* unterminated /* comment\n'a r##\"unclosed";
        assert_eq!(strip_tags_and_unescape(&RustCode(weird_rust).to_string()), weird_rust);

        let weird_html = "<!-- unclosed <div a=\"unclosed → &notanentity; <not tag>";
        assert_eq!(strip_tags_and_unescape(&HtmlCode(weird_html).to_string()), weird_html);
    }

    #[test]
    fn generated_stylesheet_includes_every_highlight_token_class() {
        let css = std::str::from_utf8(Asset::styles().bytes).expect("utf8 css");
        let kinds = [
            TokenKind::Comment,
            TokenKind::Keyword,
            TokenKind::String,
            TokenKind::Number,
            TokenKind::Constant,
            TokenKind::Type,
            TokenKind::Function,
            TokenKind::Macro,
            TokenKind::Attribute,
            TokenKind::Lifetime,
            TokenKind::Tag,
            TokenKind::Punctuation,
        ];
        for kind in kinds {
            let classes = kind.class().expect("non-plain token class");
            for utility in classes.split_whitespace() {
                assert!(
                    css.contains(&format!(".{utility}")),
                    "generated styles.css is missing `.{utility}` for {kind:?}"
                );
            }
        }
        assert!(
            css.contains(".text-gray-200"),
            "generated styles.css is missing `.text-gray-200`"
        );
    }
}
