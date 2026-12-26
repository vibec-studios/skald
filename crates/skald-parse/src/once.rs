use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error as _},
};
use toml::{
    Spanned,
    de::{DeTable, DeValue, Error, ValueDeserializer},
};

pub fn read<'de, T: Deserialize<'de>, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    let mut from = <dyn erased_serde::Deserializer>::erase(from);
    erased_serde::deserialize(&mut from).map_err(D::Error::custom)
}
pub fn toml<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    let all = DeTable::parse(text).map_err(|mut e| {
        e.set_input(Some(text));
        e
    })?;
    let from = ValueDeserializer::from(Spanned::new(all.span(), DeValue::Table(all.into_inner())));
    read(from).map_err(|e| Error::custom(e.message()))
}

#[cfg(test)]
mod tests;
