#[cfg(any(test, feature = "small"))]
mod once;

use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use toml::de::Error;

pub fn read<'de, T: Deserialize<'de>, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    #[cfg(feature = "small")]
    return once::read(from);
    #[cfg(not(feature = "small"))]
    T::deserialize(from)
}
pub fn toml<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    #[cfg(feature = "small")]
    return once::toml(text);
    #[cfg(not(feature = "small"))]
    toml::from_str(text)
}
