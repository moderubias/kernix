//! Matmul vjp.
use super::*;

impl<T: TrainFloat> Tape<T> {
    pub(super) fn matmul_vjp(
        &self,
        a: &usize,
        b: &usize,
        g: &Tensor<T>,
        send: &mut impl FnMut(usize, Tensor<T>) -> Result<(), AutogradError>,
    ) -> Result<(), AutogradError> {
        let value = |i: usize| &self.nodes[i].value;
        let av = value(*a);
        let bv = value(*b);
        let left_vector = av.rank() == 1;
        let right_vector = bv.rank() == 1;
        // A shared right matrix/vector contracts all leading input rows
        // directly. This avoids allocating a per-batch weight derivative
        // and then reducing it; all three reshapes borrow existing data.
        let k = av.shape().dims()[av.rank() - 1];
        let n = if right_vector {
            1
        } else {
            bv.shape().dims()[bv.rank() - 1]
        };
        if av.rank() > 2 && bv.rank() <= 2 && k > 0 && n > 0 {
            let rows = av.numel() / k;
            let left = av.reshape_view([rows, k], Order::C)?;
            let right = bv.reshape_view([k, n], Order::C)?;
            let seed = g.reshape_view([rows, n], Order::C)?;
            if self.nodes[*a].requires_grad {
                let dx = crate::matmul(&seed, &right.swap_axes(0, 1)?)?;
                send(*a, reshape_owned(dx, av.shape().dims())?)?;
            }
            if self.nodes[*b].requires_grad {
                let dw = crate::matmul(&left.swap_axes(0, 1)?, &seed)?;
                send(*b, reshape_owned(dw, bv.shape().dims())?)?;
            }
            return Ok(());
        }
        let left = if left_vector {
            av.reshape_view([1, av.numel()], Order::C)?
        } else {
            av.view()?
        };
        let right = if right_vector {
            bv.reshape_view([bv.numel(), 1], Order::C)?
        } else {
            bv.view()?
        };
        let seed = if left_vector || right_vector {
            let batch_rank = g.rank() - usize::from(!left_vector) - usize::from(!right_vector);
            let mut dims = g.shape().dims()[..batch_rank].to_vec();
            dims.push(left.shape().dims()[left.rank() - 2]);
            dims.push(right.shape().dims()[right.rank() - 1]);
            g.reshape_view(dims, Order::C)?
        } else {
            g.view()?
        };
        if self.nodes[*a].requires_grad {
            let rank = right.rank();
            let mut dx = crate::matmul(&seed, &right.swap_axes(rank - 2, rank - 1)?)?;
            if left_vector {
                let mut dims = dx.shape().dims().to_vec();
                dims.remove(dims.len() - 2);
                dx = reshape_owned(dx, dims)?;
            }
            send(*a, dx)?;
        }
        if self.nodes[*b].requires_grad {
            let rank = left.rank();
            let mut dw = crate::matmul(&left.swap_axes(rank - 2, rank - 1)?, &seed)?;
            if right_vector {
                let mut dims = dw.shape().dims().to_vec();
                dims.pop();
                dw = reshape_owned(dw, dims)?;
            }
            send(*b, dw)?;
        }
        Ok(())
    }
}
