use std::alloc::{Allocator, Global};
use std::borrow::Cow;
use std::fmt::{self, Display, NumBuffer, Write};

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be rendered as HTML",
    label = "`{Self}` does not implement `bluth::Html`",
    note = "add `#[derive(bluth::Element)]` to your type, or wrap a `Display` value in `bluth::Text(...)`"
)]
pub trait Html {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;

    fn size_hint(&self) -> usize {
        0
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as an HTML attribute",
    label = "`{Self}` does not implement `bluth::Attrs`",
    note = "use `bluth::attr::*`, `bluth::datastar::*`, `Target`, or a named `#[attr(name)]` field"
)]
pub trait Attrs {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

pub struct EscapedAttr<T>(pub T);

pub(crate) struct AttrEscape<'a, 'b> {
    pub(crate) f: &'a mut fmt::Formatter<'b>,
}

impl Write for AttrEscape<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let mut start = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let escaped = match b {
                b'"' => "&quot;",
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                _ => continue,
            };
            if start < i {
                self.f.write_str(&s[start..i])?;
            }
            self.f.write_str(escaped)?;
            start = i + 1;
        }
        if start < bytes.len() {
            self.f.write_str(&s[start..])?;
        }
        Ok(())
    }
}

impl<T: Display> Display for EscapedAttr<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(AttrEscape { f }, "{}", self.0)
    }
}

pub struct EscapedText<T>(pub T);

struct TextEscape<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
}

impl Write for TextEscape<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let mut start = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let escaped = match b {
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                _ => continue,
            };
            if start < i {
                self.f.write_str(&s[start..i])?;
            }
            self.f.write_str(escaped)?;
            start = i + 1;
        }
        if start < bytes.len() {
            self.f.write_str(&s[start..])?;
        }
        Ok(())
    }
}

impl<T: Display> Display for EscapedText<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(TextEscape { f }, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text<T>(pub T);

impl<T: Display> Html for Text<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(&self.0))
    }
}

impl<T: Display> Display for Text<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raw<T>(pub T);

impl<T: Display> Html for Raw<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<T: Display> Display for Raw<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rendered<T>(pub T);

impl<T: Html> Rendered<T> {
    pub fn string(&self) -> String {
        let mut buf = String::with_capacity(self.0.size_hint());
        let _ = write!(buf, "{self}");
        buf
    }
}

impl<T: Html> Display for Rendered<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_html(f)
    }
}

struct Utf8ByteSink<'a, A: Allocator> {
    buf: &'a mut Vec<u8, A>,
}

impl<A: Allocator> Write for Utf8ByteSink<'_, A> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.buf.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocatedHtml<T, A: Allocator = Global> {
    pub html: T,
    pub alloc: A,
}

impl<T: Html, A: Allocator> AllocatedHtml<T, A> {
    pub fn new(html: T, alloc: A) -> Self {
        Self { html, alloc }
    }

    pub fn into_bytes(self) -> Result<Vec<u8, A>, fmt::Error> {
        let mut buf = Vec::with_capacity_in(self.html.size_hint(), self.alloc);
        let mut sink = Utf8ByteSink { buf: &mut buf };
        write!(sink, "{}", Rendered(&self.html))?;
        Ok(buf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L: Html, R: Html> Html for Either<L, R> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Either::Left(left) => left.write_html(f),
            Either::Right(right) => right.write_html(f),
        }
    }

    fn size_hint(&self) -> usize {
        match self {
            Either::Left(left) => left.size_hint(),
            Either::Right(right) => right.size_hint(),
        }
    }
}

impl<L: Html, R: Html> Display for Either<L, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

impl<L: Attrs, R: Attrs> Attrs for Either<L, R> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Either::Left(left) => left.write_attrs(f),
            Either::Right(right) => right.write_attrs(f),
        }
    }
}

pub struct Each<I, F> {
    pub items: I,
    pub render: F,
}

pub fn each<I, F, H>(items: I, render: F) -> Each<I, F>
where
    for<'a> &'a I: IntoIterator,
    for<'a> F: Fn(<&'a I as IntoIterator>::Item) -> H,
    H: Html,
{
    Each { items, render }
}

impl<I, F, H> Html for Each<I, F>
where
    for<'a> &'a I: IntoIterator,
    for<'a> F: Fn(<&'a I as IntoIterator>::Item) -> H,
    H: Html,
{
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in &self.items {
            (self.render)(item).write_html(f)?;
        }
        Ok(())
    }
}

impl<I, F, H> Display for Each<I, F>
where
    for<'a> &'a I: IntoIterator,
    for<'a> F: Fn(<&'a I as IntoIterator>::Item) -> H,
    H: Html,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

pub struct LazyEach<F> {
    pub items: F,
}

pub fn each_iter<F, I>(items: F) -> LazyEach<F>
where
    F: Fn() -> I,
    I: IntoIterator,
    I::Item: Html,
{
    LazyEach { items }
}

impl<F, I> Html for LazyEach<F>
where
    F: Fn() -> I,
    I: IntoIterator,
    I::Item: Html,
{
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in (self.items)() {
            item.write_html(f)?;
        }
        Ok(())
    }
}

impl<F, I> Display for LazyEach<F>
where
    F: Fn() -> I,
    I: IntoIterator,
    I::Item: Html,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapOr<T, F> {
    pub value: Option<T>,
    pub fallback: F,
}

impl<T: Html, F: Html> Html for MapOr<T, F> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.value {
            Some(value) => value.write_html(f),
            None => self.fallback.write_html(f),
        }
    }

    fn size_hint(&self) -> usize {
        match &self.value {
            Some(value) => value.size_hint(),
            None => self.fallback.size_hint(),
        }
    }
}

impl<T: Html, F: Html> Display for MapOr<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

impl Html for ! {
    fn write_html(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl Attrs for ! {
    fn write_attrs(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl Html for () {
    fn write_html(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl Attrs for () {
    fn write_attrs(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl Html for str {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }

    fn size_hint(&self) -> usize {
        self.len()
    }
}

impl Html for String {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }

    fn size_hint(&self) -> usize {
        self.len()
    }
}

impl Html for Cow<'_, str> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }

    fn size_hint(&self) -> usize {
        self.len()
    }
}

impl Html for char {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }

    fn size_hint(&self) -> usize {
        self.len_utf8()
    }
}

impl Html for fmt::Arguments<'_> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

impl<F> Html for fmt::FromFn<F>
where
    F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result,
{
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

macro_rules! impl_html_int {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Html for $ty {
                fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let mut buf = NumBuffer::new();
                    f.write_str(self.format_into(&mut buf))
                }
            }
        )+
    };
}

impl_html_int!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl Html for bool {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if *self { "true" } else { "false" })
    }
}

impl Html for f32 {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl Html for f64 {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html + ?Sized> Html for &T {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_html(f)
    }

    fn size_hint(&self) -> usize {
        (**self).size_hint()
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html + ?Sized> Html for Box<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_html(f)
    }

    fn size_hint(&self) -> usize {
        (**self).size_hint()
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html> Html for Option<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(value) = self {
            value.write_html(f)?;
        }
        Ok(())
    }

    fn size_hint(&self) -> usize {
        self.as_ref().map_or(0, Html::size_hint)
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html> Html for [T] {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in self {
            item.write_html(f)?;
        }
        Ok(())
    }

    fn size_hint(&self) -> usize {
        self.iter().map(Html::size_hint).sum()
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html, const N: usize> Html for [T; N] {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_html(f)
    }

    fn size_hint(&self) -> usize {
        self.as_slice().size_hint()
    }
}

#[diagnostic::do_not_recommend]
impl<T: Html> Html for Vec<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_html(f)
    }

    fn size_hint(&self) -> usize {
        self.as_slice().size_hint()
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs + ?Sized> Attrs for &A {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attrs(f)
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs + ?Sized> Attrs for Box<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attrs(f)
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs> Attrs for Option<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(attr) = self {
            attr.write_attrs(f)?;
        }
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs> Attrs for [A] {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for attr in self {
            attr.write_attrs(f)?;
        }
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs, const N: usize> Attrs for [A; N] {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_attrs(f)
    }
}

#[diagnostic::do_not_recommend]
impl<A: Attrs> Attrs for Vec<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_attrs(f)
    }
}

macro_rules! impl_tuples {
    ($($idx:tt : $name:ident),+) => {
        #[diagnostic::do_not_recommend]
        impl<$($name: Html),+> Html for ($($name,)+) {
            fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(self.$idx.write_html(f)?;)+
                Ok(())
            }

            fn size_hint(&self) -> usize {
                0 $(+ self.$idx.size_hint())+
            }
        }

        #[diagnostic::do_not_recommend]
        impl<$($name: Attrs),+> Attrs for ($($name,)+) {
            fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(self.$idx.write_attrs(f)?;)+
                Ok(())
            }
        }
    };
}

impl_tuples!(0: T0);
impl_tuples!(0: T0, 1: T1);
impl_tuples!(0: T0, 1: T1, 2: T2);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10, 11: T11);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10, 11: T11, 12: T12);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10, 11: T11, 12: T12, 13: T13);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10, 11: T11, 12: T12, 13: T13, 14: T14);
impl_tuples!(0: T0, 1: T1, 2: T2, 3: T3, 4: T4, 5: T5, 6: T6, 7: T7, 8: T8, 9: T9, 10: T10, 11: T11, 12: T12, 13: T13, 14: T14, 15: T15);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_double_quotes() {
        let escaped = EscapedAttr(r#"hello "world""#).to_string();
        assert_eq!(escaped, "hello &quot;world&quot;");
    }

    #[test]
    fn escape_ampersand() {
        let escaped = EscapedAttr("foo & bar").to_string();
        assert_eq!(escaped, "foo &amp; bar");
    }

    #[test]
    fn escape_angle_brackets() {
        let escaped = EscapedAttr("<script>alert('xss')</script>").to_string();
        assert_eq!(escaped, "&lt;script&gt;alert('xss')&lt;/script&gt;");
    }

    #[test]
    fn escape_mixed() {
        let escaped = EscapedAttr(r#"x = "a < b && c > d""#).to_string();
        assert_eq!(escaped, "x = &quot;a &lt; b &amp;&amp; c &gt; d&quot;");
    }

    #[test]
    fn escape_text_keeps_quotes_and_escapes_html() {
        let escaped = EscapedText(r#"say "hi" & <tag>"#).to_string();
        assert_eq!(escaped, r#"say "hi" &amp; &lt;tag&gt;"#);
    }

    #[test]
    fn raw_writes_unescaped() {
        let rendered = Rendered(Raw("<!doctype html>")).to_string();
        assert_eq!(rendered, "<!doctype html>");
    }

    #[test]
    fn text_escapes_display_value() {
        let rendered = Rendered(Text("<span>&</span>")).to_string();
        assert_eq!(rendered, "&lt;span&gt;&amp;&lt;/span&gt;");
    }

    #[test]
    fn allocated_html_renders_into_custom_allocator() {
        let bytes = AllocatedHtml::new(("hi ", 42u32), Global)
            .into_bytes()
            .expect("render");
        assert_eq!(bytes, b"hi 42");
    }
}
