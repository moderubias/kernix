//! Synchronous host transfers and direct mapping.
use super::*;
impl Device<f32> for Vulkan {
    type Buffer = Buffer;
    type Error = Error;
    fn name(&self) -> &str {
        &self.name
    }
    fn synchronize(&self) -> Result<()> {
        self.device
            .poll(wgpu::PollType::Wait)
            .map_err(Error::other)?;
        Ok(())
    }
    fn upload(&self, values: Vec<f32>) -> Result<Buffer> {
        if self.direct() && !values.is_empty() {
            let buffer = checked(&self.device, || {
                self.allocate(
                    values.len(),
                    Usage::STORAGE | Usage::COPY_DST | Usage::MAP_WRITE | Usage::MAP_READ,
                )
            })?;
            buffer
                .raw
                .slice(..)
                .get_mapped_range_mut()
                .copy_from_slice(bytemuck::cast_slice(&values));
            buffer.raw.unmap();
            return Ok(buffer);
        }
        let buffer = checked(&self.device, || {
            self.allocate(
                values.len(),
                Usage::STORAGE | Usage::COPY_DST | Usage::COPY_SRC,
            )
        })?;
        if !values.is_empty() {
            checked(&self.device, || {
                self.queue
                    .write_buffer(&buffer.raw, 0, bytemuck::cast_slice(&values));
                self.queue.submit([]);
                self.synchronize()
            })?;
        }
        Ok(buffer)
    }
    fn download(&self, buffer: &Buffer) -> Result<Vec<f32>> {
        self.validate(buffer)?;
        let mut out = Vec::new();
        if buffer.is_empty() {
            return Ok(out);
        }
        out.try_reserve_exact(buffer.len).map_err(Error::other)?;
        let staging;
        let source = if self.direct() {
            buffer
        } else {
            staging = checked(&self.device, || {
                self.allocate(buffer.len, Usage::COPY_DST | Usage::MAP_READ)
            })?;
            checked(&self.device, || {
                let mut encoder = self.device.create_command_encoder(&Default::default());
                encoder.copy_buffer_to_buffer(&buffer.raw, 0, &staging.raw, 0, buffer.raw.size());
                self.queue.submit([encoder.finish()]);
                Ok(())
            })?;
            &staging
        };
        checked(&self.device, || {
            let slice = source.raw.slice(..);
            let (send, recv) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |r| {
                let _ = send.send(r);
            });
            self.synchronize()?;
            recv.recv().map_err(Error::other)?.map_err(Error::other)?;
            out.extend_from_slice(bytemuck::cast_slice(&slice.get_mapped_range()));
            source.raw.unmap();
            Ok(out)
        })
    }
}
