use std::fmt::{self, Display};
use std::marker::PhantomData;

use crate::Error;

pub trait Signals: Sized {
    fn signal_map(&self) -> Result<SignalMap, Error>;
    fn from_signal_map(map: &SignalMap) -> Result<Self, Error>;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalRef(pub &'static str);

impl Display for SignalRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}", self.0)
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
        urlencoding::decode(encoded)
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
        let json = serde_json::to_string(&self.values).map_err(|_| fmt::Error)?;
        f.write_str(&json)
    }
}
