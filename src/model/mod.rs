mod gpu;
mod gpu_overview;
mod memory;
mod pcie_link;
mod power;

pub use self::{gpu::Gpu, gpu_overview::GPUOverview, memory::Memory, pcie_link::PcieLink, power::Power};
