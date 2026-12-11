use std::borrow::Cow;
use std::fmt::{self, Display};
use std::io;
use std::marker::PhantomData;
use std::ops::{BitAnd, BitOr, Not as StdNot};

use crate::Error;
use crate::attr::AttrValue;
use crate::html::{Attrs, Either, EscapedAttr};

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as Datastar signals",
    label = "`{Self}` does not implement `bluth::Signals`",
    note = "add `#[derive(bluth::Signals)]` to your struct"
)]
pub trait Signals: Sized {
    fn write_signals_json(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    fn signal_map(&self) -> Result<SignalMap, Error>;
    fn from_signal_map(map: &SignalMap) -> Result<Self, Error>;
}

struct FmtByteSink<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    failed: bool,
}

impl io::Write for FmtByteSink<'_, '_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let s = std::str::from_utf8(buf)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        if self.f.write_str(s).is_err() {
            self.failed = true;
            return Err(io::Error::other("fmt write failed"));
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn write_json_value<T: serde::Serialize + ?Sized>(
    value: &T,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut sink = FmtByteSink { f, failed: false };
    serde_json::to_writer(&mut sink, value).map_err(|_| fmt::Error)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalJson<S>(pub S);

impl<S: Signals> Display for SignalJson<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_signals_json(f)
    }
}

impl<S: Signals> AttrValue for SignalJson<S> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

impl<S: Signals> Attrs for SignalJson<S> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-signals=\"{}\"", EscapedAttr(self))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalJsonRef<'a, S>(pub &'a S);

impl<S: Signals> Display for SignalJsonRef<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_signals_json(f)
    }
}

impl<S: Signals> AttrValue for SignalJsonRef<'_, S> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

impl<S: Signals> Attrs for SignalJsonRef<'_, S> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-signals=\"{}\"", EscapedAttr(self))
    }
}

pub struct SignalKey<T> {
    pub name: &'static str,
    value: PhantomData<fn() -> T>,
}

impl<T> SignalKey<T> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            value: PhantomData,
        }
    }

    pub const fn reference(&self) -> SignalRef {
        SignalRef(self.name)
    }

    pub fn entry(&self, value: T) -> Result<SignalEntry, Error>
    where
        T: serde::Serialize,
    {
        let json = serde_json::to_value(value).map_err(|err| Error::Serialize(err.to_string()))?;
        Ok(SignalEntry {
            name: self.name,
            value: json,
        })
    }
}

impl<T> Copy for SignalKey<T> {}

impl<T> Clone for SignalKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> fmt::Debug for SignalKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SignalKey").field(&self.name).finish()
    }
}

impl<T> PartialEq for SignalKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<T> Eq for SignalKey<T> {}

impl<T> AsRef<str> for SignalKey<T> {
    fn as_ref(&self) -> &str {
        self.name
    }
}

pub struct ComputedKey<T> {
    pub name: &'static str,
    value: PhantomData<fn() -> T>,
}

impl<T> ComputedKey<T> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            value: PhantomData,
        }
    }

    pub const fn reference(&self) -> SignalRef {
        SignalRef(self.name)
    }
}

impl<T> Copy for ComputedKey<T> {}

impl<T> Clone for ComputedKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> fmt::Debug for ComputedKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ComputedKey").field(&self.name).finish()
    }
}

impl<T> PartialEq for ComputedKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<T> Eq for ComputedKey<T> {}

impl<T> AsRef<str> for ComputedKey<T> {
    fn as_ref(&self) -> &str {
        self.name
    }
}

impl<T> Display for ComputedKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalRef(pub &'static str);

impl Display for SignalRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.0)
    }
}

impl AttrValue for SignalRef {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a compatible value for signal type `{T}`",
    label = "`{Self}` does not implement `bluth::signal::SignalValue<{T}>`"
)]
pub trait SignalValue<T>: serde::Serialize {}

impl<T: serde::Serialize> SignalValue<T> for T {}
impl SignalValue<String> for &str {}
impl SignalValue<String> for str {}
impl SignalValue<String> for Cow<'_, str> {}
impl SignalValue<Option<String>> for Option<&str> {}
impl<T: serde::Serialize> SignalValue<Vec<T>> for &[T] {}
impl<T: serde::Serialize, const N: usize> SignalValue<Vec<T>> for [T; N] where
    [T; N]: serde::Serialize
{
}

pub struct SignalPatchList<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    wrote: bool,
}

impl<'a, 'b> SignalPatchList<'a, 'b> {
    pub(crate) fn new(f: &'a mut fmt::Formatter<'b>) -> Self {
        Self { f, wrote: false }
    }

    pub fn entry<V: serde::Serialize + ?Sized>(&mut self, name: &str, value: &V) -> fmt::Result {
        if self.wrote {
            self.f.write_str(",")?;
        }
        self.wrote = true;
        write_json_value(name, self.f)?;
        self.f.write_str(":")?;
        write_json_value(value, self.f)
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as a Datastar signal patch",
    label = "`{Self}` does not implement `bluth::SignalPatch`",
    note = "pass `(SignalKey, value)`, a tuple of patches, `SignalJson(&signals)`, or `SignalMap`"
)]
pub trait SignalPatch {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result;

    fn write_signal_object(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        let mut list = SignalPatchList::new(f);
        self.write_signal_patch(&mut list)?;
        f.write_str("}")
    }
}

impl SignalPatch for ! {
    fn write_signal_patch(&self, _list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        match *self {}
    }
}

impl SignalPatch for () {
    fn write_signal_patch(&self, _list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        Ok(())
    }
}

impl<T, V: SignalValue<T>> SignalPatch for (SignalKey<T>, V) {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        list.entry(self.0.name, &self.1)
    }
}

impl SignalPatch for SignalEntry {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        list.entry(self.name, &self.value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicSignal<K, V> {
    pub name: K,
    pub value: V,
}

impl<K, V> DynamicSignal<K, V> {
    pub const fn new(name: K, value: V) -> Self {
        Self { name, value }
    }
}

impl<K: AsRef<str>, V: serde::Serialize> SignalPatch for DynamicSignal<K, V> {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        list.entry(self.name.as_ref(), &self.value)
    }
}

impl SignalPatch for SignalMap {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        for (name, value) in &self.values {
            list.entry(name, value)?;
        }
        Ok(())
    }
}

impl<S: Signals> SignalPatch for SignalJson<S> {
    fn write_signal_patch(&self, _list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        Ok(())
    }

    fn write_signal_object(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_signals_json(f)
    }
}

impl<S: Signals> SignalPatch for SignalJsonRef<'_, S> {
    fn write_signal_patch(&self, _list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        Ok(())
    }

    fn write_signal_object(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_signals_json(f)
    }
}

#[diagnostic::do_not_recommend]
impl<P: SignalPatch + ?Sized> SignalPatch for &P {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        (**self).write_signal_patch(list)
    }

    fn write_signal_object(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_signal_object(f)
    }
}

#[diagnostic::do_not_recommend]
impl<P: SignalPatch> SignalPatch for Option<P> {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        if let Some(patch) = self {
            patch.write_signal_patch(list)?;
        }
        Ok(())
    }
}

impl<L: SignalPatch, R: SignalPatch> SignalPatch for Either<L, R> {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        match self {
            Either::Left(left) => left.write_signal_patch(list),
            Either::Right(right) => right.write_signal_patch(list),
        }
    }
}

#[diagnostic::do_not_recommend]
impl<P: SignalPatch> SignalPatch for [P] {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        for patch in self {
            patch.write_signal_patch(list)?;
        }
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl<P: SignalPatch, const N: usize> SignalPatch for [P; N] {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        self.as_slice().write_signal_patch(list)
    }
}

#[diagnostic::do_not_recommend]
impl<P: SignalPatch> SignalPatch for Vec<P> {
    fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
        self.as_slice().write_signal_patch(list)
    }
}

macro_rules! impl_signal_patch_tuples {
    ($($idx:tt : $name:ident),+) => {
        #[diagnostic::do_not_recommend]
        impl<$($name: SignalPatch),+> SignalPatch for ($($name,)+) {
            fn write_signal_patch(&self, list: &mut SignalPatchList<'_, '_>) -> fmt::Result {
                $(self.$idx.write_signal_patch(list)?;)+
                Ok(())
            }
        }
    };
}

impl_signal_patch_tuples!(0: P0);
impl_signal_patch_tuples!(0: P0, 1: P1);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2, 3: P3);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2, 3: P3, 4: P4);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2, 3: P3, 4: P4, 5: P5);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2, 3: P3, 4: P4, 5: P5, 6: P6);
impl_signal_patch_tuples!(0: P0, 1: P1, 2: P2, 3: P3, 4: P4, 5: P5, 6: P6, 7: P7);

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as a Datastar expression",
    label = "`{Self}` does not implement `bluth::SignalExpr`",
    note = "pass a `SignalKey<T>`, `SignalRef`, expression struct (`Not`, `And`, `Or`, `Equal`, `Empty`, `Assign`, ...), or `RawExpr(...)`"
)]
pub trait SignalExpr {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

#[diagnostic::do_not_recommend]
impl<E: SignalExpr + ?Sized> SignalExpr for &E {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_expr(f)
    }
}

impl<T> SignalExpr for SignalKey<T> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.name)
    }
}

impl<T> SignalExpr for ComputedKey<T> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.name)
    }
}

impl SignalExpr for SignalRef {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExprDisplay<E>(pub E);

impl<E: SignalExpr> Display for ExprDisplay<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_expr(f)
    }
}

impl<E: SignalExpr> AttrValue for ExprDisplay<E> {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawExpr<V>(pub V);

impl<V: Display> SignalExpr for RawExpr<V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<V: Display> Display for RawExpr<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Not<E>(pub E);

impl<E: SignalExpr> SignalExpr for Not<E> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("!")?;
        self.0.write_expr(f)
    }
}

impl<E: SignalExpr> Display for Not<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct And<L, R>(pub L, pub R);

impl<L: SignalExpr, R: SignalExpr> SignalExpr for And<L, R> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        self.0.write_expr(f)?;
        f.write_str(" && ")?;
        self.1.write_expr(f)?;
        f.write_str(")")
    }
}

impl<L: SignalExpr, R: SignalExpr> Display for And<L, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Or<L, R>(pub L, pub R);

impl<L: SignalExpr, R: SignalExpr> SignalExpr for Or<L, R> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        self.0.write_expr(f)?;
        f.write_str(" || ")?;
        self.1.write_expr(f)?;
        f.write_str(")")
    }
}

impl<L: SignalExpr, R: SignalExpr> Display for Or<L, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Equal<T, V>(pub SignalKey<T>, pub V);

impl<T, V: SignalValue<T>> SignalExpr for Equal<T, V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} === ", self.0.name)?;
        write_json_value(&self.1, f)
    }
}

impl<T, V: SignalValue<T>> Display for Equal<T, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotEqual<T, V>(pub SignalKey<T>, pub V);

impl<T, V: SignalValue<T>> SignalExpr for NotEqual<T, V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} !== ", self.0.name)?;
        write_json_value(&self.1, f)
    }
}

impl<T, V: SignalValue<T>> Display for NotEqual<T, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreaterThan<T, V>(pub SignalKey<T>, pub V);

impl<T, V: SignalValue<T>> SignalExpr for GreaterThan<T, V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} > ", self.0.name)?;
        write_json_value(&self.1, f)
    }
}

impl<T, V: SignalValue<T>> Display for GreaterThan<T, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LessThan<T, V>(pub SignalKey<T>, pub V);

impl<T, V: SignalValue<T>> SignalExpr for LessThan<T, V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} < ", self.0.name)?;
        write_json_value(&self.1, f)
    }
}

impl<T, V: SignalValue<T>> Display for LessThan<T, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Empty(pub SignalKey<String>);

impl SignalExpr for Empty {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.length === 0", self.0.name)
    }
}

impl Display for Empty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotEmpty(pub SignalKey<String>);

impl SignalExpr for NotEmpty {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.length > 0", self.0.name)
    }
}

impl Display for NotEmpty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assign<T, V>(pub SignalKey<T>, pub V);

impl<T, V: SignalValue<T>> SignalExpr for Assign<T, V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} = ", self.0.name)?;
        write_json_value(&self.1, f)
    }
}

impl<T, V: SignalValue<T>> Display for Assign<T, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Toggle(pub SignalKey<bool>);

impl SignalExpr for Toggle {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${0} = !${0}", self.0.name)
    }
}

impl Display for Toggle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

impl StdNot for SignalKey<bool> {
    type Output = Not<Self>;

    fn not(self) -> Self::Output {
        Not(self)
    }
}

impl<R: SignalExpr> BitAnd<R> for SignalKey<bool> {
    type Output = And<Self, R>;

    fn bitand(self, rhs: R) -> Self::Output {
        And(self, rhs)
    }
}

impl<R: SignalExpr> BitOr<R> for SignalKey<bool> {
    type Output = Or<Self, R>;

    fn bitor(self, rhs: R) -> Self::Output {
        Or(self, rhs)
    }
}

impl<E: SignalExpr, R: SignalExpr> BitAnd<R> for Not<E> {
    type Output = And<Self, R>;

    fn bitand(self, rhs: R) -> Self::Output {
        And(self, rhs)
    }
}

impl<E: SignalExpr, R: SignalExpr> BitOr<R> for Not<E> {
    type Output = Or<Self, R>;

    fn bitor(self, rhs: R) -> Self::Output {
        Or(self, rhs)
    }
}

impl<L: SignalExpr, R: SignalExpr, O: SignalExpr> BitAnd<O> for And<L, R> {
    type Output = And<Self, O>;

    fn bitand(self, rhs: O) -> Self::Output {
        And(self, rhs)
    }
}

impl<L: SignalExpr, R: SignalExpr, O: SignalExpr> BitOr<O> for Or<L, R> {
    type Output = Or<Self, O>;

    fn bitor(self, rhs: O) -> Self::Output {
        Or(self, rhs)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalEntry {
    pub name: &'static str,
    pub value: serde_json::Value,
}

impl SignalEntry {
    pub fn new<T: serde::Serialize>(key: SignalKey<T>, value: T) -> Result<Self, Error> {
        key.entry(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SignalMap {
    pub values: serde_json::Map<String, serde_json::Value>,
}

impl SignalMap {
    pub fn from_entries(entries: Vec<SignalEntry>) -> Self {
        let mut values = serde_json::Map::with_capacity(entries.len());
        for entry in entries {
            values.insert(entry.name.to_string(), entry.value);
        }
        Self { values }
    }

    pub fn from_signals<S: Signals>(signals: &S) -> Result<Self, Error> {
        signals.signal_map()
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, Error> {
        let value = Self::value_from_slice(bytes)?;
        Self::from_object(value)
    }

    pub fn from_query(query: &str) -> Result<Self, Error> {
        let encoded = Self::datastar_param(query)?;
        let json = Self::decode(encoded)?;
        json.parse()
    }

    pub fn signal<T>(&self, key: SignalKey<T>) -> Result<T, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        let value = self.value(key.name)?;
        Self::deserialize(value)
    }

    pub fn optional_signal<T>(&self, key: SignalKey<Option<T>>) -> Result<Option<T>, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        self.optional(key.name)
    }

    pub fn str(&self, name: &str) -> Option<&str> {
        self.values.get(name).and_then(|value| value.as_str())
    }

    pub fn optional<T>(&self, name: &str) -> Result<Option<T>, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        match self.values.get(name) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(value) => Self::deserialize(value).map(Some),
        }
    }

    fn value_from_slice(bytes: &[u8]) -> Result<serde_json::Value, Error> {
        serde_json::from_slice(bytes).map_err(|err| Error::Json(err.to_string()))
    }

    fn value_from_str(json: &str) -> Result<serde_json::Value, Error> {
        serde_json::from_str(json).map_err(|err| Error::Json(err.to_string()))
    }

    fn datastar_param(query: &str) -> Result<&str, Error> {
        let encoded = query.split('&').find_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            (key == "datastar").then_some(value)
        });
        encoded.ok_or(Error::MissingDatastarQuery)
    }

    fn decode(encoded: &str) -> Result<String, Error> {
        let with_spaces = encoded.replace('+', " ");
        urlencoding::decode(&with_spaces)
            .map(|cow| cow.into_owned())
            .map_err(|err| Error::Decode(err.to_string()))
    }

    fn from_object(value: serde_json::Value) -> Result<Self, Error> {
        match value {
            serde_json::Value::Object(values) => Ok(Self { values }),
            _ => Err(Error::Json("expected a JSON object".to_string())),
        }
    }

    fn value(&self, name: &'static str) -> Result<&serde_json::Value, Error> {
        self.values.get(name).ok_or(Error::MissingSignal(name))
    }

    fn deserialize<T>(value: &serde_json::Value) -> Result<T, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        serde_json::from_value(value.clone()).map_err(|err| Error::Json(err.to_string()))
    }
}

impl std::str::FromStr for SignalMap {
    type Err = Error;

    fn from_str(json: &str) -> Result<Self, Self::Err> {
        let value = Self::value_from_str(json)?;
        Self::from_object(value)
    }
}

impl Display for SignalMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_json_value(&self.values, f)
    }
}

impl AttrValue for SignalMap {
    fn write_attr(&self, name: &dyn Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " {name}=\"{}\"", EscapedAttr(self))
    }
}
