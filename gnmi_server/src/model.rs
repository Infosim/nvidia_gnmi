use yang_model::{YangContainer, YangLeaf, YangList, YangListContainer};

#[derive(Debug, YangContainer)]
pub struct Memory {
  pub total: YangLeaf<u32>,
  pub used: YangLeaf<u32>,
  pub reserved: Option<YangLeaf<u32>>,
  pub free: YangLeaf<u32>,
  pub utilization: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Power {
  pub current_draw: YangLeaf<f64>,
  pub limit: Option<YangLeaf<f64>>,
}

#[derive(Debug, YangContainer)]
pub struct Generation {
  pub current: YangLeaf<u8>,
  pub max: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Width {
  pub current: YangLeaf<u8>,
  pub max: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct PcieLink {
  pub generation: Generation,
  pub width: Width,
}

#[derive(Debug, YangContainer)]
pub struct PciLocation {
  pub domain: YangLeaf<u16>,
  pub bus: YangLeaf<u8>,
  pub device: YangLeaf<u8>,
  pub function: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Gpu {
  pub pci_address: YangLeaf<String>,
  pub pci_location: PciLocation,
  pub name: YangLeaf<String>,
  pub utilization: YangLeaf<u8>,
  pub temperature: YangLeaf<u8>,
  pub fan_speed: Option<YangLeaf<u8>>,
  pub memory: Memory,
  pub power: Power,
  pub pcie_link: PcieLink,
}

impl YangListContainer for Gpu {
  fn get_key(&self) -> &str { &self.pci_address.0 }
}

#[derive(Debug, YangContainer)]
pub struct GpusOverview {
  pub driver_version: Option<YangLeaf<String>>,
  pub count: YangLeaf<u8>,
  pub gpus: YangList<Gpu>,
}

#[cfg(feature = "fake")]
mod sampled {
  use rand_distr::{Binomial, Distribution, Normal};

  use super::*;

  const RTX_4090_MEMORY: u32 = 24564;
  const RTX_4000_ADA_MEMORY: u32 = 20475;

  lazy_static::lazy_static! {
      static ref RTX_4000_ADA_MEM_USED: Binomial = Binomial::new(45, 0.85).unwrap();
      static ref RTX_4000_ADA_MEM_RESERVED: Binomial = Binomial::new(25, 0.95).unwrap();

      static ref RTX_4090_MEM_USED: Binomial = Binomial::new(120, 0.85).unwrap();
      static ref RTX_4090_MEM_RESERVED: Binomial = Binomial::new(30, 0.95).unwrap();

      static ref FAN_SPEED: Binomial = Binomial::new(45, 0.95).unwrap();
      static ref TEMPERATURE: Binomial = Binomial::new(50, 0.9).unwrap();
  }

  impl Memory {
    fn sample(total: u32, used_binomial: Binomial, reserved_binomial: Binomial) -> Memory {
      let mut rng = rand::rng();

      let used = used_binomial.sample(&mut rng) as u32;
      let reserved = reserved_binomial.sample(&mut rng) as u32;

      let free = total - used - reserved;

      Self {
        free: free.into(),
        reserved: Some(reserved.into()),
        total: total.into(),
        used: used.into(),
        utilization: 0.into(),
      }
    }

    pub fn rtx_4000_ada() -> Self {
      Self::sample(RTX_4000_ADA_MEMORY, *RTX_4000_ADA_MEM_USED, *RTX_4000_ADA_MEM_RESERVED)
    }

    pub fn rtx_4090() -> Self {
      Self::sample(RTX_4090_MEMORY, *RTX_4000_ADA_MEM_USED, *RTX_4090_MEM_RESERVED)
    }
  }

  impl Power {
    pub fn rtx_4000_ada() -> Self {
      let current_draw = Normal::new(13.0, 2.0).unwrap().sample(&mut rand::rng());
      Self { current_draw: current_draw.into(), limit: Some(130.0.into()) }
    }

    pub fn sample_rtx_4090() -> Self {
      let current_draw = Normal::new(30.0, 5.0).unwrap().sample(&mut rand::rng());
      Self { current_draw: current_draw.into(), limit: Some(480.0.into()) }
    }
  }

  impl Default for PcieLink {
    fn default() -> Self {
      Self {
        generation: Generation { current: 1.into(), max: 4.into() },
        width: Width { current: 4.into(), max: 16.into() },
      }
    }
  }

  impl PciLocation {
    pub fn new(domain: u16, bus: u8, device: u8, function: u8) -> Self {
      Self {
        domain: domain.into(),
        bus: bus.into(),
        device: device.into(),
        function: function.into(),
      }
    }

    pub fn address_string(&self) -> String {
      format!("{:04x}:{:02x}:{:02x}.{}", self.domain.0, self.bus.0, self.device.0, self.function.0)
    }
  }

  impl Gpu {
    pub fn sample_rtx_4000_ada(domain: u16, bus: u8, device: u8, function: u8) -> Self {
      let mut rng = rand::rng();
      let pci_location = PciLocation::new(domain, bus, device, function);

      Self {
        pci_address: pci_location.address_string().into(),
        pci_location,
        name: "NVIDIA RTX 4000 Ada Generation".into(),
        fan_speed: Some((FAN_SPEED.sample(&mut rng) as u8).into()),
        temperature: (TEMPERATURE.sample(&mut rng) as u8).into(),
        utilization: 0.into(),
        pcie_link: PcieLink::default(),
        memory: Memory::rtx_4000_ada(),
        power: Power::rtx_4000_ada(),
      }
    }

    pub fn sample_rtx_4090(domain: u16, bus: u8, device: u8, function: u8) -> Self {
      let mut rng = rand::rng();
      let pci_location = PciLocation::new(domain, bus, device, function);

      Self {
        pci_address: pci_location.address_string().into(),
        pci_location,
        name: "NVIDIA GeForce RTX 4090".into(),
        fan_speed: Some((FAN_SPEED.sample(&mut rng) as u8).into()),
        temperature: (TEMPERATURE.sample(&mut rng) as u8).into(),
        utilization: 0.into(),
        pcie_link: PcieLink::default(),
        memory: Memory::rtx_4090(),
        power: Power::sample_rtx_4090(),
      }
    }
  }
}
