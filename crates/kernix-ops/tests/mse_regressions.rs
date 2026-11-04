//! MSE accuracy at the dtype range boundaries and existing error contracts.
use kernix_core::tensor::Tensor;
use kernix_ops::neural::mse_loss;

#[test]
fn repeated_subnormal_squares_survive_mean_reduction() {
    let x = Tensor::from_values([4], vec![2.0f64.powi(-537); 4]).unwrap();
    let zero = Tensor::<f64>::zeros([4]).unwrap();
    assert_eq!(mse_loss(&x, &zero).unwrap(), f64::from_bits(1));
    let x = Tensor::from_values([4], vec![2.0f32.powi(-74); 4]).unwrap();
    let zero = Tensor::<f32>::zeros([4]).unwrap();
    assert_eq!(mse_loss(&x, &zero).unwrap(), f32::from_bits(2));
}

#[test]
fn subnormal_mean_is_independent_of_leading_zeros() {
    for zero_at in 0..4 {
        let mut values = vec![2.0f64.powi(-537); 4];
        values[zero_at] = 0.;
        let x = Tensor::from_values([4], values).unwrap();
        assert_eq!(
            mse_loss(&x, &Tensor::<f64>::zeros([4]).unwrap()).unwrap(),
            f64::from_bits(1)
        );
    }
}

#[test]
fn mse_keeps_strides_shapes_and_nonfinite_errors() {
    let x = Tensor::from_values([2, 2], vec![1., 2., 3., 4.]).unwrap();
    let reversed = x.reverse_axis(1).unwrap();
    let y = Tensor::from_values([2, 2], vec![1., 2., 3., 4.]).unwrap();
    assert_eq!(mse_loss(&reversed, &y).unwrap(), 1.);
    assert!(mse_loss(&x, &Tensor::<f64>::zeros([4]).unwrap()).is_err());
    for value in [f64::NAN, f64::INFINITY, f64::MAX] {
        let x = Tensor::from_values([1], vec![value]).unwrap();
        assert!(mse_loss(&x, &Tensor::<f64>::zeros([1]).unwrap()).is_err());
    }
    let empty = Tensor::<f64>::zeros([0]).unwrap();
    assert!(mse_loss(&empty, &empty).is_err());
}
