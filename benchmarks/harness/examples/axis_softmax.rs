//! Isolate the interior-axis and reversed-view paths from the usual row-softmax case.
#[path = "../src/profile.rs"]
mod profile;

use kernix::{Tensor, log_softmax, softmax};
use serde_json::json;
use std::{hint::black_box, time::Instant};

fn measure(name: &str, expected: &[f64], mut call: impl FnMut() -> Tensor<f64>) {
    let output = call();
    assert_eq!(output.storage_slice().len(), expected.len());
    let mut error = 0.0f64;
    for (&x, &y) in output.storage_slice().iter().zip(expected) {
        let diff = (x - y).abs();
        assert!(diff.is_finite() && diff <= 2e-13);
        error = error.max(diff);
    }
    for _ in 0..5 {
        drop(black_box(call()));
    }
    let data = if cfg!(feature = "allocation-counting") {
        profile::count(|| drop(black_box(call())))
    } else {
        let samples: Vec<_> = (0..51)
            .map(|_| {
                let start = Instant::now();
                drop(black_box(call()));
                start.elapsed().as_nanos() as u64
            })
            .collect();
        json!({"samples_ns":samples})
    };
    println!(
        "{}",
        json!({"workload":name,"result":data,"max_error":error})
    );
}

fn main() {
    let (batches, width, inner) = (8, 64, 32);
    let len = batches * width * inner;
    let input: Vec<_> = (0..len)
        .map(|i| ((i * 13) % 127) as f64 / 16. - 4.)
        .collect();
    let mut reference = vec![0.; len];
    let mut log_reference = vec![0.; len];
    let mut reversed_reference = vec![0.; len];
    for b in 0..batches {
        for j in 0..inner {
            let offset = |k| (b * width + k) * inner + j;
            // The small bounded fixture allows a direct, unshifted oracle.
            let sum = (0..width)
                .map(|k: usize| input[offset(k)].exp())
                .sum::<f64>();
            for k in 0..width {
                let p = input[offset(k)].exp() / sum;
                reference[offset(k)] = p;
                log_reference[offset(k)] = p.ln();
                reversed_reference[offset(width - 1 - k)] = p;
            }
        }
    }
    let a = Tensor::from_values([batches, width, inner], input).unwrap();
    let reversed = a.reverse_axis(1).unwrap();
    measure("softmax_axis1", &reference, || {
        softmax(black_box(&a), 1).unwrap()
    });
    measure("log_softmax_axis1", &log_reference, || {
        log_softmax(black_box(&a), 1).unwrap()
    });
    measure("softmax_reversed_axis1", &reversed_reference, || {
        softmax(black_box(&reversed), 1).unwrap()
    });
}
