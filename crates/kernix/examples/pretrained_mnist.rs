//! Run dacorvo/mnist-mlp on a drawn seven or a batch of raw 28×28 grayscale images.
//! See docs/PRETRAINED.md for the pinned weights and preprocessing contract.
use kernix::{Tensor, argmax_axis, nn::Linear, relu, softmax, training::Parameter};
use safetensors::{Dtype, SafeTensors};
use std::{env, ffi::OsStr, fs::File, io::Read};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PIXELS: usize = 28 * 28;
const MAX_BATCH: usize = 64;

fn parameter(file: &SafeTensors<'_>, name: &str, shape: &[usize]) -> Result<Parameter<f32>> {
    let view = file.tensor(name)?;
    if view.dtype() != Dtype::F32 || view.shape() != shape {
        return Err(format!(
            "{name} expects F32 {shape:?}, found {:?} {:?}",
            view.dtype(),
            view.shape()
        )
        .into());
    }
    let mut values = Vec::new();
    values.try_reserve_exact(view.data().len() / 4)?;
    for bytes in view.data().chunks_exact(4) {
        values.push(f32::from_le_bytes(bytes.try_into()?));
    }
    Ok(Parameter::new(Tensor::from_values(shape, values)?)?)
}

fn linear(file: &SafeTensors<'_>, name: &str, input: usize, output: usize) -> Result<Linear<f32>> {
    // Both PyTorch and Kernix store weights in [out, in] order.
    Ok(Linear {
        weight: parameter(file, &format!("{name}.weight"), &[output, input])?,
        bias: parameter(file, &format!("{name}.bias"), &[output])?,
    })
}

struct Mnist {
    input: Linear<f32>,
    mid: Linear<f32>,
    output: Linear<f32>,
}

impl Mnist {
    fn load(bytes: &[u8]) -> Result<Self> {
        let file = SafeTensors::deserialize(bytes)?;
        Ok(Self {
            input: linear(&file, "input_layer", PIXELS, 256)?,
            mid: linear(&file, "mid_layer", 256, 256)?,
            output: linear(&file, "output_layer", 256, 10)?,
        })
    }

    fn predict(&self, pixels: &[u8]) -> Result<Tensor<f32>> {
        if pixels.is_empty() || pixels.len() % PIXELS != 0 || pixels.len() > MAX_BATCH * PIXELS {
            return Err("expected 1 to 64 raw grayscale images of 784 bytes each".into());
        }
        let mut values = Vec::new();
        values.try_reserve_exact(pixels.len())?;
        values.extend(
            pixels
                .iter()
                .map(|&p| (f32::from(p) / 255.0 - 0.1307) / 0.3081),
        );
        let x = Tensor::from_values([pixels.len() / PIXELS, PIXELS], values)?;
        let x = relu(&self.input.forward(&x)?)?;
        let x = relu(&self.mid.forward(&x)?)?;
        Ok(softmax(&self.output.forward(&x)?, -1)?)
    }
}

fn seven() -> [u8; PIXELS] {
    let mut image = [0; PIXELS];
    for (y, row) in image.chunks_exact_mut(28).enumerate() {
        if (7..10).contains(&y) {
            row[6..22].fill(255);
        } else if (10..26).contains(&y) {
            let end = 22 - (y - 10) / 2;
            row[end - 3..end].fill(255);
        }
    }
    image
}

fn read(path: &OsStr, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(limit + 1)?;
    File::open(path)?
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(format!("{path:?} exceeds {limit} bytes").into());
    }
    Ok(bytes)
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let usage = "usage: pretrained_mnist MODEL.safetensors [IMAGES.raw]";
    let path = args.next().ok_or(usage)?;
    let images = args.next();
    if args.next().is_some() {
        return Err(usage.into());
    }
    let model = Mnist::load(&read(&path, 2 * 1024 * 1024)?)?;
    let pixels = images
        .map(|path| read(&path, PIXELS * MAX_BATCH))
        .transpose()?;
    let probabilities = model.predict(pixels.as_deref().unwrap_or(&seven()))?;
    let digits = argmax_axis(&probabilities, -1, false)?;
    for (digit, row) in digits
        .storage_slice()
        .iter()
        .zip(probabilities.storage_slice().chunks_exact(10))
    {
        println!("digit={digit} probabilities={row:?}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use safetensors::{serialize, tensor::TensorView};

    #[test]
    fn loaded_network_classifies_each_image_independently() -> Result<()> {
        // Route one pixel through both hidden layers to class 7. A black image
        // produces a negative normalized value, which ReLU must zero.
        let mut input = vec![0; 256 * PIXELS * 4];
        let offset = (7 * 28 + 6) * 4;
        input[offset..offset + 4].copy_from_slice(&1f32.to_le_bytes());
        let mut mid = vec![0; 256 * 256 * 4];
        mid[..4].copy_from_slice(&1f32.to_le_bytes());
        let mut output = vec![0; 10 * 256 * 4];
        output[7 * 256 * 4..][..4].copy_from_slice(&1f32.to_le_bytes());
        let f32_view = |shape, data| TensorView::new(Dtype::F32, shape, data);
        let bytes = serialize(
            [
                ("input_layer.weight", f32_view(vec![256, PIXELS], &input)?),
                ("input_layer.bias", f32_view(vec![256], &[0; 256 * 4])?),
                ("mid_layer.weight", f32_view(vec![256, 256], &mid)?),
                ("mid_layer.bias", f32_view(vec![256], &[0; 256 * 4])?),
                ("output_layer.weight", f32_view(vec![10, 256], &output)?),
                ("output_layer.bias", f32_view(vec![10], &[0; 10 * 4])?),
            ],
            None,
        )?;
        let model = Mnist::load(&bytes)?;
        let batch = [seven(), [0; PIXELS]];
        let p = model.predict(batch.as_flattened())?;
        assert_eq!(p.shape().dims(), &[2, 10]);
        let exp = ((1.0f32 - 0.1307) / 0.3081).exp();
        assert!((p.storage_slice()[7] - exp / (exp + 9.0)).abs() < 1e-6);
        assert!(
            p.storage_slice()[10..]
                .iter()
                .all(|v| (*v - 0.1).abs() < 1e-6)
        );
        assert!(model.predict(&[]).is_err());
        assert!(model.predict(&[0; PIXELS - 1]).is_err());
        Ok(())
    }

    #[test]
    fn rejects_incompatible_or_nonfinite_weights() -> Result<()> {
        let nan = f32::NAN.to_le_bytes();
        let data = serialize(
            [
                ("bad", TensorView::new(Dtype::F32, vec![1], &nan)?),
                ("int", TensorView::new(Dtype::I32, vec![1], &[0; 4])?),
                ("wrong", TensorView::new(Dtype::F32, vec![1, 1], &[0; 4])?),
            ],
            None,
        )?;
        let file = SafeTensors::deserialize(&data)?;
        for name in ["missing", "bad", "int", "wrong"] {
            assert!(parameter(&file, name, &[1]).is_err(), "{name}");
        }
        assert!(Mnist::load(&data[..data.len() - 1]).is_err());
        Ok(())
    }
}
