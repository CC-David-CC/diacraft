//! Primitive optional appearance values. Invalid types are consumed without a value tree.
use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;
#[derive(Debug, Default)]
pub(crate) enum Setting {
    #[default]
    Missing,
    Null,
    Object,
    Number(f64),
    Text(String),
    Invalid,
}
impl<'de> Deserialize<'de> for Setting {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Setting;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a primitive appearance value")
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Setting, E> {
                Ok(Setting::Number(v))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Setting, E> {
                Ok(Setting::Number(v as f64))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Setting, E> {
                Ok(Setting::Number(v as f64))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Setting, E> {
                Ok(Setting::Text(v.to_owned()))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Setting, E> {
                Ok(Setting::Text(v))
            }
            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Setting, E> {
                Ok(Setting::Invalid)
            }
            fn visit_unit<E: de::Error>(self) -> Result<Setting, E> {
                Ok(Setting::Null)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Setting, A::Error> {
                while a.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Setting::Invalid)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Setting, A::Error> {
                while a.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Setting::Object)
            }
        }
        d.deserialize_any(V)
    }
}
