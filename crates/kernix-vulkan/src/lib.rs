//! Synchronous Vulkan execution for Kernix. No host fallback.
#![forbid(unsafe_code)]
use kernix_core::{
    device::Device,
    layout::{Layout, Order},
    shape::Kahen,
    storage::StorageBuffer,
    tensor::Tensor,
};
use kernix_ops::execution::MatmulDevice;
use pollster::block_on;
use std::{io::Error, sync::Arc};
use wgpu::{BufferUsages as Usage, util::DeviceExt};

type Result<T> = std::io::Result<T>;
/// A row-major f32 tensor stored in a Vulkan context.
pub type Matrix = Tensor<f32, Kahen, Buffer>;

/// Physical f32 storage. The private owner prevents cross-context submission.
pub struct Buffer {
    owner: Arc<wgpu::Device>,
    raw: wgpu::Buffer,
    len: usize,
}

impl StorageBuffer<f32> for Buffer {
    fn len(&self) -> usize {
        self.len
    }
}

/// One synchronous context. Error scopes must not interleave between callers.
pub struct Vulkan {
    device: Arc<wgpu::Device>,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    name: String,
    _single_caller: std::marker::PhantomData<std::cell::Cell<()>>,
}

fn checked<T>(device: &wgpu::Device, f: impl FnOnce() -> Result<T>) -> Result<T> {
    use wgpu::ErrorFilter::*;
    let filters = [OutOfMemory, Internal, Validation];
    for filter in filters {
        device.push_error_scope(filter);
    }
    let mut result = f();
    for _ in filters {
        if let Some(error) = block_on(device.pop_error_scope()) {
            result = Err(Error::other(error));
        }
    }
    result
}

impl Vulkan {
    /// Select a hardware Vulkan adapter and compile the shader once.
    pub fn new() -> Result<Self> {
        Self::open(|kind| {
            matches!(
                kind,
                wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::DiscreteGpu
            )
        })
    }

    fn open(accept: impl Fn(wgpu::DeviceType) -> bool) -> Result<Self> {
        // Instance::new panics if this target was built with no usable backend.
        if !wgpu::Instance::enabled_backend_features().contains(wgpu::Backends::VULKAN) {
            return Err(Error::other("Vulkan is unavailable on this build target"));
        }
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        });
        let adapter = instance
            .enumerate_adapters(wgpu::Backends::VULKAN)
            .into_iter()
            .find(|adapter| accept(adapter.get_info().device_type))
            .ok_or_else(|| Error::other("no hardware Vulkan GPU"))?;
        let info = adapter.get_info();
        let name = info.name;
        // Only map storage directly on integrated GPUs. PCIe devices keep
        // their compute buffers device-local and use staging for readback.
        let required_features = if info.device_type == wgpu::DeviceType::IntegratedGpu {
            adapter.features() & wgpu::Features::MAPPABLE_PRIMARY_BUFFERS
        } else {
            wgpu::Features::empty()
        };
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features,
            ..Default::default()
        }))
        .map_err(Error::other)?;
        let pipeline = checked(&device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Kernix matmul"),
                source: wgpu::ShaderSource::Wgsl(include_str!("matmul.wgsl").into()),
            });
            Ok(
                device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: None,
                    layout: None,
                    module: &module,
                    entry_point: Some("main"),
                    compilation_options: Default::default(),
                    cache: None,
                }),
            )
        })?;
        Ok(Self {
            device: Arc::new(device),
            queue,
            pipeline,
            name,
            _single_caller: Default::default(),
        })
    }

    fn validate(&self, buffer: &Buffer) -> Result<()> {
        if !Arc::ptr_eq(&self.device, &buffer.owner) {
            return Err(Error::other("foreign GPU buffer"));
        }
        Ok(())
    }

    fn direct(&self) -> bool {
        self.device
            .features()
            .contains(wgpu::Features::MAPPABLE_PRIMARY_BUFFERS)
    }

    fn allocate(&self, len: usize, usage: Usage) -> Result<Buffer> {
        let limits = self.device.limits();
        let size = u64::try_from(len.max(1))
            .ok()
            .and_then(|n| n.checked_mul(4))
            .filter(|&n| {
                n <= limits.max_buffer_size
                    && n <= u64::from(limits.max_storage_buffer_binding_size)
            })
            .ok_or_else(|| Error::other("matrix exceeds device buffer limit"))?;
        let raw = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: usage.contains(Usage::MAP_WRITE),
        });
        Ok(Buffer {
            owner: self.device.clone(),
            raw,
            len,
        })
    }

    /// Build a tightly packed row-major matrix and transfer the input once.
    pub fn matrix(&self, shape: [usize; 2], values: Vec<f32>) -> Result<Matrix> {
        let layout = layout(shape)?;
        if layout.shape().numel() != values.len() {
            return Err(Error::other("matrix length mismatch"));
        }
        Matrix::from_buffer(self.upload(values)?, layout).map_err(Error::other)
    }
}

fn layout(shape: [usize; 2]) -> Result<Layout<Kahen>> {
    Layout::contiguous(Kahen::new(shape).map_err(Error::other)?, Order::C).map_err(Error::other)
}

mod matmul;
mod transfer;

#[cfg(test)]
#[path = "../tests/fixtures/device.rs"]
mod tests;
