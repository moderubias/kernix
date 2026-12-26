//! Codec.
use super::*;

impl<T: TrainFloat> Checkpoint<T> {
    /// Encode version-one little-endian values with a trailing checksum. Only
    /// f32/f64 dtype identifiers are supported. No platform-native pointers are stored.
    pub fn to_bytes(&self) -> Result<Vec<u8>, CheckpointError> {
        if T::DTYPE != 1 && T::DTYPE != 2 {
            return Err(invalid("unsupported checkpoint dtype"));
        }
        let mut out = b"KRNXCK01".to_vec();
        out.extend_from_slice(&1u16.to_le_bytes());
        out.push(T::DTYPE);
        write_size(&mut out, self.entries.len());
        for e in &self.entries {
            write_size(&mut out, e.name.len());
            out.extend_from_slice(e.name.as_bytes());
            write_size(&mut out, e.value.rank());
            for &dim in e.value.shape().dims() {
                write_size(&mut out, dim);
            }
            write_size(&mut out, e.value.numel());
            for &value in e.value.storage_slice() {
                write_float(&mut out, value);
            }
        }
        out.push(u8::from(self.adam.is_some()));
        if let Some(o) = self.adam {
            for value in [o.learning_rate, o.beta1, o.beta2, o.epsilon, o.weight_decay] {
                write_float(&mut out, value);
            }
            for e in &self.entries {
                out.push(u8::from(e.state.is_some()));
                if let Some(s) = &e.state {
                    out.extend_from_slice(&s.step.to_le_bytes());
                    write_float(&mut out, s.beta1_power);
                    write_float(&mut out, s.beta2_power);
                    for &value in s.m.iter().chain(&s.v) {
                        write_float(&mut out, value);
                    }
                }
            }
        }
        let digest = checksum(&out);
        out.extend_from_slice(&digest.to_le_bytes());
        Ok(out)
    }
    /// Validate and decode a bounded byte slice. Reject unknown version/dtype,
    /// checksum failure, duplicate names, overflow, nonfinite values, invalid Adam
    /// state, trailing bytes and truncated payloads before returning a snapshot.
    /// Allocation lengths are bounded by checked remaining payload lengths.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CheckpointError> {
        if bytes.len() < 28 {
            return Err(invalid("truncated header"));
        }
        let payload = &bytes[..bytes.len() - 8];
        let stored = u64::from_le_bytes(bytes[bytes.len() - 8..].try_into().expect("eight bytes"));
        if checksum(payload) != stored {
            return Err(invalid("checksum mismatch"));
        }
        let mut r = Reader {
            bytes: payload,
            position: 0,
        };
        if r.take(8)? != b"KRNXCK01" || r.array::<2>()? != 1u16.to_le_bytes() {
            return Err(invalid("unknown checkpoint magic/version"));
        }
        let dtype = r.array::<1>()?[0];
        if dtype != T::DTYPE || !(dtype == 1 || dtype == 2) {
            return Err(invalid("dtype mismatch or unsupported dtype"));
        }
        let count = r.size()?;
        if count > r.remaining() / 24 {
            return Err(invalid("parameter count exceeds payload"));
        }
        let mut entries = Vec::with_capacity(count);
        let mut names = BTreeSet::new();
        for _ in 0..count {
            let length = r.size()?;
            let name = core::str::from_utf8(r.take(length)?)
                .map_err(|_| invalid("invalid UTF-8 name"))?
                .to_string();
            if name.is_empty() || !names.insert(name.clone()) {
                return Err(invalid("empty or duplicate parameter name"));
            }
            let rank = r.size()?;
            if rank > r.remaining() / 8 {
                return Err(invalid("rank exceeds payload"));
            }
            let mut dims = Vec::with_capacity(rank);
            for _ in 0..rank {
                dims.push(r.size()?);
            }
            let shape = Kahen::new(dims).map_err(TrainingError::from)?;
            let len = r.size()?;
            if len != shape.numel() {
                return Err(invalid("element count mismatch"));
            }
            let data = r.values::<T>(len)?;
            let value = Tensor::from_vec(data, shape, Order::C).map_err(TrainingError::from)?;
            entries.push(Entry {
                name,
                value,
                state: None,
            });
        }
        let adam = match r.array::<1>()?[0] {
            0 => None,
            1 => {
                let options = AdamOptions {
                    learning_rate: r.float()?,
                    beta1: r.float()?,
                    beta2: r.float()?,
                    epsilon: r.float()?,
                    weight_decay: r.float()?,
                };
                Adam::from_options(options)?;
                for e in &mut entries {
                    match r.array::<1>()?[0] {
                        0 => (),
                        1 => {
                            let step = u64::from_le_bytes(r.array()?);
                            let beta1_power = r.float()?;
                            let beta2_power = r.float()?;
                            if step == 0
                                || beta1_power < T::zero()
                                || beta1_power >= T::one()
                                || beta2_power < T::zero()
                                || beta2_power >= T::one()
                            {
                                return Err(invalid("invalid Adam counter or powers"));
                            }
                            let m = r.values(e.value.numel())?;
                            let v = r.values(e.value.numel())?;
                            if v.iter().any(|x| *x < T::zero()) {
                                return Err(invalid("negative Adam second moment"));
                            }
                            e.state = Some(SavedState {
                                m,
                                v,
                                step,
                                beta1_power,
                                beta2_power,
                            });
                        }
                        _ => return Err(invalid("invalid optimizer-state presence flag")),
                    }
                }
                Some(options)
            }
            _ => return Err(invalid("invalid optimizer presence flag")),
        };
        if r.remaining() != 0 {
            return Err(invalid("trailing payload bytes"));
        }
        Ok(Self { entries, adam })
    }
}
fn write_size(out: &mut Vec<u8>, value: usize) {
    out.extend_from_slice(&(value as u64).to_le_bytes());
}
fn write_float<T: TrainFloat>(out: &mut Vec<u8>, value: T) {
    if T::DTYPE == 1 {
        out.extend_from_slice(&(value.to_f64() as f32).to_bits().to_le_bytes());
    } else {
        out.extend_from_slice(&value.to_f64().to_bits().to_le_bytes());
    }
}
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}
struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }
    fn take(&mut self, len: usize) -> Result<&'a [u8], CheckpointError> {
        let end = self
            .position
            .checked_add(len)
            .ok_or_else(|| invalid("length overflow"))?;
        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or_else(|| invalid("truncated payload"))?;
        self.position = end;
        Ok(bytes)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], CheckpointError> {
        Ok(self.take(N)?.try_into().expect("fixed byte count"))
    }
    fn size(&mut self) -> Result<usize, CheckpointError> {
        usize::try_from(u64::from_le_bytes(self.array()?))
            .map_err(|_| invalid("dimension outside usize range"))
    }
    fn float<T: TrainFloat>(&mut self) -> Result<T, CheckpointError> {
        let value = if T::DTYPE == 1 {
            f32::from_bits(u32::from_le_bytes(self.array()?)) as f64
        } else {
            f64::from_bits(u64::from_le_bytes(self.array()?))
        };
        let value = T::from_f64(value);
        if !FloatMath::is_finite(value) {
            return Err(invalid("nonfinite checkpoint scalar"));
        }
        Ok(value)
    }
    fn values<T: TrainFloat>(&mut self, len: usize) -> Result<Vec<T>, CheckpointError> {
        let size = if T::DTYPE == 1 { 4 } else { 8 };
        if len > self.remaining() / size {
            return Err(invalid("element count exceeds payload"));
        }
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push(self.float()?);
        }
        Ok(out)
    }
}
