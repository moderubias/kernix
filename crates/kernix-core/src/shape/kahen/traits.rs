//! Traits.
use super::*;

impl Shape for Kahen {
    #[inline]
    fn dims(&self) -> &[usize] {
        &self.dims
    }
}

impl AsRef<[usize]> for Kahen {
    #[inline]
    fn as_ref(&self) -> &[usize] {
        &self.dims
    }
}

impl Index<usize> for Kahen {
    type Output = usize;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.dims[index]
    }
}

impl<'a> IntoIterator for &'a Kahen {
    type Item = &'a usize;
    type IntoIter = core::slice::Iter<'a, usize>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.dims.iter()
    }
}

impl<const N: usize> TryFrom<[usize; N]> for Kahen {
    type Error = ShapeError;

    #[inline]
    fn try_from(dims: [usize; N]) -> Result<Self, Self::Error> {
        Self::new(dims)
    }
}

impl TryFrom<&[usize]> for Kahen {
    type Error = ShapeError;

    #[inline]
    fn try_from(dims: &[usize]) -> Result<Self, Self::Error> {
        Self::new(dims)
    }
}

impl<const N: usize> From<Kotei<N>> for Kahen {
    #[inline]
    fn from(shape: Kotei<N>) -> Self {
        Self::from_validated_dims(shape.dims_array())
    }
}

impl<const N: usize> From<&Kotei<N>> for Kahen {
    #[inline]
    fn from(shape: &Kotei<N>) -> Self {
        Self::from_validated_dims(shape.dims_array())
    }
}

impl TryFrom<Vec<usize>> for Kahen {
    type Error = ShapeError;
    fn try_from(dims: Vec<usize>) -> Result<Self, Self::Error> {
        validate_dims(&dims)?;
        Ok(Self {
            dims: SmallVec::from_vec(dims),
        })
    }
}

impl fmt::Display for Kahen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.dims())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Kahen {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(self.dims(), serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Kahen {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let dims = <Vec<usize> as serde::Deserialize>::deserialize(deserializer)?;
        Self::try_from(dims).map_err(serde::de::Error::custom)
    }
}
