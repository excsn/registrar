//! Readers for fields Porkbun sends in more than one JSON type.

use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use std::{collections::HashMap, fmt::Display, str::FromStr};

#[derive(Deserialize)]
#[serde(untagged)]
enum Scalar {
  Text(String),
  Integer(i64),
  Float(f64),
  Bool(bool),
}

impl Scalar {
  fn into_text(self) -> String {
    match self {
      Scalar::Text(value) => value,
      Scalar::Integer(value) => value.to_string(),
      Scalar::Float(value) => value.to_string(),
      Scalar::Bool(value) => u8::from(value).to_string(),
    }
  }
}

/// Text or a number, as text. Null is empty text.
pub(crate) fn text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
  Ok(optional_text(deserializer)?.unwrap_or_default())
}

/// Text, a number or null.
pub(crate) fn optional_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
  Ok(Option::<Scalar>::deserialize(deserializer)?.map(Scalar::into_text))
}

fn parse<E: serde::de::Error, T: FromStr<Err: Display>>(value: &str) -> Result<T, E> {
  value.parse().map_err(|e| E::custom(format_args!("invalid number {value:?}: {e}")))
}

/// A number, which may be sent as text.
pub(crate) fn number<'de, D: Deserializer<'de>, T: FromStr<Err: Display>>(deserializer: D) -> Result<T, D::Error> {
  parse(&text(deserializer)?)
}

/// A number, which may be sent as text. Null and empty text are `None`.
pub(crate) fn optional_number<'de, D: Deserializer<'de>, T: FromStr<Err: Display>>(
  deserializer: D,
) -> Result<Option<T>, D::Error> {
  match optional_text(deserializer)? {
    Some(value) if !value.is_empty() => parse(&value).map(Some),
    _ => Ok(None),
  }
}

/// A list of numbers, which may be sent as text.
pub(crate) fn numbers<'de, D: Deserializer<'de>, T: FromStr<Err: Display>>(deserializer: D) -> Result<Vec<T>, D::Error> {
  let values = Vec::<Scalar>::deserialize(deserializer)?;
  values.into_iter().map(|value| parse(&value.into_text())).collect()
}

/// 1 or 0, sent as a number, text or a boolean.
pub(crate) fn flag<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
  let value = text(deserializer)?;
  Ok(u8::from(!matches!(value.as_str(), "" | "0" | "no" | "false")))
}

/// A map, which PHP encodes as `[]` when it is empty.
pub(crate) fn map<'de, D: Deserializer<'de>, T: DeserializeOwned>(
  deserializer: D,
) -> Result<HashMap<String, T>, D::Error> {
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum MapOrList<T> {
    Map(HashMap<String, T>),
    List([(); 0]),
  }
  Ok(match Option::<MapOrList<T>>::deserialize(deserializer)? {
    Some(MapOrList::Map(map)) => map,
    Some(MapOrList::List(_)) | None => HashMap::new(),
  })
}

/// An object, which PHP encodes as `[]` when it is empty.
pub(crate) fn object<'de, D: Deserializer<'de>, T: DeserializeOwned>(deserializer: D) -> Result<Option<T>, D::Error> {
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum ObjectOrList<T> {
    List([(); 0]),
    Object(T),
  }
  Ok(match Option::<ObjectOrList<T>>::deserialize(deserializer)? {
    Some(ObjectOrList::Object(object)) => Some(object),
    Some(ObjectOrList::List(_)) | None => None,
  })
}
