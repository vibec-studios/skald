use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error as _},
};
use toml::de::Error;

pub fn read<'de, T: Deserialize<'de>, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    #[cfg(feature = "small")]
    return once(from);
    #[cfg(not(feature = "small"))]
    T::deserialize(from)
}
pub fn toml<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    #[cfg(feature = "small")]
    return toml_once(text);
    #[cfg(not(feature = "small"))]
    toml::from_str(text)
}

#[cfg(any(test, feature = "small"))]
fn once<'de, T: Deserialize<'de>, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    let mut from = <dyn erased_serde::Deserializer>::erase(from);
    erased_serde::deserialize(&mut from).map_err(D::Error::custom)
}
#[cfg(any(test, feature = "small"))]
fn toml_once<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    let from = toml::de::Deserializer::parse(text)?;
    once(from).map_err(|e| Error::custom(e.to_string().trim_end()))
}

#[cfg(test)]
mod tests;
