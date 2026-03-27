use serde::Deserialize;

pub fn deserialize_string_as_number<'de, D, N>(deserializer: D) -> Result<N, D::Error>
where 
    D: serde::Deserializer<'de>,
    N: std::str::FromStr,
    N::Err: std::fmt::Display

{
    let str = String::deserialize(deserializer)?;
    return str.parse().map_err(serde::de::Error::custom)
}
