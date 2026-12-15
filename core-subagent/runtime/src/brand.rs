//! Domain brands share the exact underlying primitive at run time. Each label
//! is generated once per program, even if declared by multiple source modules.
use crate::wire::WireText;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, marker::PhantomData};

#[repr(transparent)]
pub struct Branded<B, V>(V, PhantomData<fn() -> B>);
impl<B, V> Branded<B, V> {
    pub fn new(value: V) -> Self {
        Self(value, PhantomData)
    }
    pub fn value(&self) -> &V {
        &self.0
    }
    pub fn into_inner(self) -> V {
        self.0
    }
}
impl<B, V: Clone> Clone for Branded<B, V> {
    fn clone(&self) -> Self {
        Self::new(self.0.clone())
    }
}
impl<B, V: Copy> Copy for Branded<B, V> {}
impl<B, V: fmt::Debug> fmt::Debug for Branded<B, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl<B, V: PartialEq> PartialEq for Branded<B, V> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<B, V: Eq> Eq for Branded<B, V> {}
impl<B, V: Serialize> Serialize for Branded<B, V> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}
impl<'de, B, V: Deserialize<'de>> Deserialize<'de> for Branded<B, V> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        V::deserialize(d).map(Self::new)
    }
}

pub type BrandedString<B> = Branded<B, WireText>;
pub type BrandedNumber<B> = Branded<B, f64>;
impl<B> From<WireText> for BrandedString<B> {
    fn from(value: WireText) -> Self {
        Self::new(value)
    }
}
impl<B> From<f64> for BrandedNumber<B> {
    fn from(value: f64) -> Self {
        Self::new(value)
    }
}
pub fn brand_string<B>(value: impl Into<BrandedString<B>>) -> BrandedString<B> {
    value.into()
}
pub fn brand_number<B>(value: impl Into<BrandedNumber<B>>) -> BrandedNumber<B> {
    value.into()
}
