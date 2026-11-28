use std::borrow::Cow;
use std::fmt::{self, Display, Write};
use std::marker::PhantomData;

pub trait Html {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

pub trait Attrs {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

pub struct EscapedAttr<T>(pub T);

struct AttrEscape<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
}

impl Write for AttrEscape<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            match ch {
                '"' => self.f.write_str("&quot;")?,
                '&' => self.f.write_str("&amp;")?,
                '<' => self.f.write_str("&lt;")?,
                '>' => self.f.write_str("&gt;")?,
                _ => self.f.write_char(ch)?,
            }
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
        for ch in s.chars() {
            match ch {
                '&' => self.f.write_str("&amp;")?,
                '<' => self.f.write_str("&lt;")?,
                '>' => self.f.write_str("&gt;")?,
                _ => self.f.write_char(ch)?,
            }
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

impl<T: Html> Display for Rendered<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_html(f)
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

pub struct Formatted<F>(pub F);

pub fn formatted<F>(render: F) -> Formatted<F>
where
    F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result,
{
    Formatted(render)
}

impl<F> Display for Formatted<F>
where
    F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (self.0)(f)
    }
}

impl<F> Html for Formatted<F>
where
    F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result,
{
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

pub struct Each<I, T, F> {
    pub items: I,
    pub render: F,
    item: PhantomData<fn(&T)>,
}

pub fn each<I, T, F, H>(items: I, render: F) -> Each<I, T, F>
where
    I: AsRef<[T]>,
    F: Fn(&T) -> H,
    H: Html,
{
    Each {
        items,
        render,
        item: PhantomData,
    }
}

impl<I, T, F, H> Html for Each<I, T, F>
where
    I: AsRef<[T]>,
    F: Fn(&T) -> H,
    H: Html,
{
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in self.items.as_ref() {
            (self.render)(item).write_html(f)?;
        }
        Ok(())
    }
}

impl<I, T, F, H> Display for Each<I, T, F>
where
    I: AsRef<[T]>,
    F: Fn(&T) -> H,
    H: Html,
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
}

impl<T: Html, F: Html> Display for MapOr<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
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
}

impl Html for String {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

impl Html for Cow<'_, str> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

impl Html for char {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", EscapedText(self))
    }
}

macro_rules! impl_html_primitive {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Html for $ty {
                fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{}", self)
                }
            }
        )+
    };
}

impl_html_primitive!(
    bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

impl<T: Html + ?Sized> Html for &T {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_html(f)
    }
}

impl<T: Html + ?Sized> Html for Box<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_html(f)
    }
}

impl<T: Html> Html for Option<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(value) = self {
            value.write_html(f)?;
        }
        Ok(())
    }
}

impl<T: Html> Html for [T] {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in self {
            item.write_html(f)?;
        }
        Ok(())
    }
}

impl<T: Html, const N: usize> Html for [T; N] {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_html(f)
    }
}

impl<T: Html> Html for Vec<T> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_html(f)
    }
}

impl<A: Attrs + ?Sized> Attrs for &A {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attrs(f)
    }
}

impl<A: Attrs + ?Sized> Attrs for Box<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_attrs(f)
    }
}

impl<A: Attrs> Attrs for Option<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(attr) = self {
            attr.write_attrs(f)?;
        }
        Ok(())
    }
}

impl<A: Attrs> Attrs for [A] {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for attr in self {
            attr.write_attrs(f)?;
        }
        Ok(())
    }
}

impl<A: Attrs, const N: usize> Attrs for [A; N] {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_attrs(f)
    }
}

impl<A: Attrs> Attrs for Vec<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().write_attrs(f)
    }
}

macro_rules! impl_tuples {
    ($($idx:tt : $name:ident),+) => {
        impl<$($name: Html),+> Html for ($($name,)+) {
            fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(self.$idx.write_html(f)?;)+
                Ok(())
            }
        }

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
}
