//! Matrix dispatch and checked output reuse.
use super::*;

impl MatmulDevice<f32> for Vulkan {
    type KernelError = Error;

    fn matmul(&self, left: &Matrix, right: &Matrix) -> Result<Matrix> {
        let [m, k, n] = self.dimensions(left, right)?;
        let layout = layout([m, n])?;
        let len = layout.shape().numel();
        let out = checked(&self.device, || {
            self.allocate(
                len,
                Usage::STORAGE
                    | Usage::COPY_DST
                    | if self.direct() {
                        Usage::MAP_READ
                    } else {
                        Usage::COPY_SRC
                    },
            )
        })?;

        if len != 0 && k != 0 {
            self.dispatch(left, right, &out, [m, k, n])?;
        }
        // wgpu zero-initializes untouched buffers, including empty contractions.
        Matrix::from_buffer(out, layout).map_err(Error::other)
    }
}

impl Vulkan {
    fn dimensions(&self, left: &Matrix, right: &Matrix) -> Result<[usize; 3]> {
        for input in [left, right] {
            self.validate(input.storage().buffer())?;
            if !input.layout().is_c_contiguous() || input.layout().origin() != 0 {
                return Err(Error::other("expected C order at origin zero"));
            }
        }
        let (&[m, k], &[r, n]) = (left.shape().dims(), right.shape().dims()) else {
            return Err(Error::other("expected rank two"));
        };
        if k != r {
            return Err(Error::other("inner dimensions differ"));
        }

        Ok([m, k, n])
    }

    /// Overwrite an existing packed `[m,n]` GPU result without allocating a new
    /// matrix. Inputs and output must belong to this context. A zero inner
    /// dimension clears the output. Checks precede submission. Device failures
    /// after submission can leave the destination partially written.
    pub fn matmul_into(&self, left: &Matrix, right: &Matrix, output: &mut Matrix) -> Result<()> {
        let [m, k, n] = self.dimensions(left, right)?;
        let out = output.storage().buffer();
        self.validate(out)?;
        if output.shape().dims() != [m, n]
            || output.layout().origin() != 0
            || !output.layout().is_c_contiguous()
            || out.len() != output.layout().numel()
        {
            return Err(Error::other(
                "expected packed C-order output with shape [m,n]",
            ));
        }
        if out.is_empty() {
            return Ok(());
        }
        if k == 0 {
            return checked(&self.device, || {
                let mut encoder = self.device.create_command_encoder(&Default::default());
                encoder.clear_buffer(&out.raw, 0, None);
                self.queue.submit([encoder.finish()]);
                self.synchronize()
            });
        }
        self.dispatch(left, right, out, [m, k, n])
    }

    fn dispatch(
        &self,
        left: &Matrix,
        right: &Matrix,
        out: &Buffer,
        [m, k, n]: [usize; 3],
    ) -> Result<()> {
        // Nonempty inputs and output fit the storage binding limit in bytes.
        let (m, k, n) = (m as u32, k as u32, n as u32);
        let (x, y) = (n.div_ceil(32), m.div_ceil(32));
        if x.max(y) > self.device.limits().max_compute_workgroups_per_dimension {
            return Err(Error::other("dispatch too large"));
        }
        checked(&self.device, || {
            let dims = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    usage: Usage::UNIFORM,
                    contents: bytemuck::cast_slice(&[m, k, n, 0]),
                });
            let buffers = [
                &left.storage().buffer().raw,
                &right.storage().buffer().raw,
                &out.raw,
                &dims,
            ];
            let entries: [_; 4] = std::array::from_fn(|i| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: buffers[i].as_entire_binding(),
            });
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            let mut encoder = self.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(x, y, 1);
            }
            self.queue.submit([encoder.finish()]);
            self.synchronize()
        })
    }
}
