use crate::base64::Base64;
use crate::hash::DeepHashItem;
use crate::types::BaseTag;

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use ar_errors::*;

/// Transaction tag.
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct Tag<T> {
    pub name: T,
    pub value: T,
}

/// Implemented to create [`Tag`]s from utf-8 strings.
pub trait FromUtf8Strs<T> {
    fn from_utf8_strs(name: &str, value: &str) -> Result<T>;
}

impl FromUtf8Strs<Tag<Base64>> for Tag<Base64> {
    fn from_utf8_strs(name: &str, value: &str) -> Result<Self> {
        let b64_name = Base64::from_utf8_str(name)?;
        let b64_value = Base64::from_utf8_str(value)?;

        Ok(Self {
            name: b64_name,
            value: b64_value,
        })
    }
}

impl FromUtf8Strs<Tag<String>> for Tag<String> {
    fn from_utf8_strs(name: &str, value: &str) -> Result<Self> {
        let name = String::from(name);
        let value = String::from(value);

        Ok(Self { name, value })
    }
}

pub trait ToItems<'a, T> {
    fn to_deep_hash_item(&'a self) -> Result<DeepHashItem>;
}

impl<'a> ToItems<'a, Vec<Tag<Base64>>> for Vec<Tag<Base64>> {
    fn to_deep_hash_item(&'a self) -> Result<DeepHashItem> {
        Ok(DeepHashItem::List(
            self.iter()
                .map(|t| t.to_deep_hash_item().unwrap())
                .collect(),
        ))
    }
}

impl<'a> ToItems<'a, Tag<Base64>> for Tag<Base64> {
    fn to_deep_hash_item(&'a self) -> Result<DeepHashItem> {
        Ok(DeepHashItem::List(vec![
            DeepHashItem::Blob(self.name.0.to_vec()),
            DeepHashItem::Blob(self.value.0.to_vec()),
        ]))
    }
}

#[cfg(feature = "serde")]
use serde::{ser::SerializeStruct, Serialize, Serializer};

#[cfg(feature = "serde")]
impl Serialize for Tag<Base64> {
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut s = serializer.serialize_struct("Tag", 2)?;
        s.serialize_field("name", &self.name.to_string())?;
        s.serialize_field("value", &self.value.to_string())?;

        s.end()
    }
}

impl From<&BaseTag> for Tag<Base64> {
    fn from(base_tag: &BaseTag) -> Self {
        Tag {
            name: base_tag.name.clone(),
            value: base_tag.value.clone(),
        }
    }
}
