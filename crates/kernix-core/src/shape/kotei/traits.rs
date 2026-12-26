//! Traits.
use super::*;

impl<const N: usize> Shape for Kotei<N> {
    #[inline]
    fn dims(&self) -> &[usize] {
        &self.dims
    }

    #[inline]
    fn rank(&self) -> usize {
        N
    }
}

impl<const N: usize> AsRef<[usize]> for Kotei<N> {
    #[inline]
    fn as_ref(&self) -> &[usize] {
        &self.dims
    }
}

impl<const N: usize> Index<usize> for Kotei<N> {
    type Output = usize;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.dims[index]
    }
}

impl<'a, const N: usize> IntoIterator for &'a Kotei<N> {
    type Item = &'a usize;
    type IntoIter = core::slice::Iter<'a, usize>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.dims.iter()
    }
}

impl<const N: usize> TryFrom<[usize; N]> for Kotei<N> {
    type Error = ShapeError;

    #[inline]
    fn try_from(dims: [usize; N]) -> Result<Self, Self::Error> {
        Self::new(dims)
    }
}

impl<const N: usize> TryFrom<&Kahen> for Kotei<N> {
    type Error = ShapeError;

    fn try_from(shape: &Kahen) -> Result<Self, Self::Error> {
        if shape.rank() != N {
            return Err(ShapeError::RankMismatch {
                expected: N,
                actual: shape.rank(),
            });
        }

        let dims: [usize; N] = shape
            .dims()
            .try_into()
            .expect("Kahen rank was checked before conversion");

        Ok(Self { dims })
    }
}

impl<const N: usize> TryFrom<Kahen> for Kotei<N> {
    type Error = ShapeError;

    #[inline]
    fn try_from(shape: Kahen) -> Result<Self, Self::Error> {
        Self::try_from(&shape)
    }
}

impl<const N: usize> TryFrom<&[usize]> for Kotei<N> {
    type Error = ShapeError;
    fn try_from(dims: &[usize]) -> Result<Self, Self::Error> {
        let dims = dims.try_into().map_err(|_| ShapeError::RankMismatch {
            expected: N,
            actual: dims.len(),
        })?;
        Self::new(dims)
    }
}

impl<const N: usize> fmt::Display for Kotei<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.dims())
    }
}

#[cfg(feature = "serde")]
impl<const N: usize> serde::Serialize for Kotei<N> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(self.dims(), serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, const N: usize> serde::Deserialize<'de> for Kotei<N> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let shape = <Kahen as serde::Deserialize>::deserialize(deserializer)?;
        Self::try_from(shape).map_err(serde::de::Error::custom)
    }
}
