# Classify handwritten digits with pretrained weights

The [Rust example](../crates/kernix/examples/pretrained_mnist.rs) runs
[dacorvo/mnist-mlp](https://huggingface.co/dacorvo/mnist-mlp/tree/7ed1e96d182395fd7380ea8495b9eb2364ce9dc1)
on the CPU. The model is published under Apache-2.0. Only its 1.03 MiB SafeTensors
file is needed. The example runs locally without Python, training or a GPU.

## Run the example

From the repository root, download the pinned file and verify its SHA-256.
The commands below use Bash and Linux coreutils.

```sh
mkdir -p target
curl -fL --retry 3 -o target/mnist.safetensors \
  https://huggingface.co/dacorvo/mnist-mlp/resolve/7ed1e96d182395fd7380ea8495b9eb2364ce9dc1/model.safetensors
echo '59dfd2968fc0c60192c8e41ecff29f9271ec625684c9c3368ceae4166d089aec  target/mnist.safetensors' | sha256sum -c - &&
  cargo run --locked -p kernix --example pretrained_mnist -- target/mnist.safetensors
```

With only the model path, the example draws a seven in memory. Look for
`digit=7` followed by ten probabilities in digit order, from 0 through 9.

## Supply your own images

Pass a second file containing 1–64 consecutive 28 × 28 grayscale images.
Each image is 784 bytes in row-major order, with a bright stroke on a dark
background. Use raw bytes without a header, compression or prior normalization.
For example, to extract the first ten images from a decompressed MNIST test file,
skip its 16-byte IDX header.

```sh
dd if=t10k-images-idx3-ubyte of=target/digits.raw bs=1 skip=16 count=7840
cargo run --locked -p kernix --example pretrained_mnist -- target/mnist.safetensors target/digits.raw
```

The example prints one prediction per image. The first ten predicted digits
for this checkpoint are `7 2 1 0 4 1 4 9 6 9`.

## Adapt the loader

SafeTensors stores named arrays. The Rust code supplies the
[network](https://huggingface.co/dacorvo/mnist-mlp/blob/7ed1e96d182395fd7380ea8495b9eb2364ce9dc1/modeling_mlp.py)
and [preprocessing](https://huggingface.co/dacorvo/mnist-mlp/blob/7ed1e96d182395fd7380ea8495b9eb2364ce9dc1/README.md).
For a different network, check both against the model author’s implementation.

| Layer | F32 weight shape | F32 bias shape | Activation |
|---|---|---|---|
| `input_layer` | `[256, 784]` | `[256]` | ReLU |
| `mid_layer` | `[256, 256]` | `[256]` | ReLU |
| `output_layer` | `[10, 256]` | `[10]` | Softmax on the last axis |

- Reuse `parameter` and `linear` for fully connected layers with
  `<name>.weight` and `<name>.bias` keys. Kernix uses PyTorch’s `[out, in]`
  convention. Keep that order when loading.
- `Mnist::load` decodes little-endian F32 values into owned tensors once.
  It checks names, dtypes and shapes. `Parameter::new` rejects nonfinite weights.
  The example limits model files to 2 MiB.
- Reuse the loaded model across calls to `predict`. Each byte becomes
  `(pixel / 255.0 - 0.1307) / 0.3081`. The output shape is `[batch, 10]`.
- In a separate application, add `safetensors = "0.8"` alongside `kernix`.
  The reader is an example dependency. Kernix’s own [checkpoint format](USER_GUIDE.md#update-save-and-resume)
  also supports saving optimizer state for training.

The offline CI test builds a small synthetic signal in the same six tensors
and checks batch predictions and invalid inputs. It needs no model download.

```sh
cargo test --locked -p kernix --example pretrained_mnist
```
