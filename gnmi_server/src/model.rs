use yang_model::{YangContainer, YangLeaf, YangList, YangListContainer};

#[derive(Debug, YangContainer)]
pub struct Memory {
  pub total: YangLeaf<u32>,
  pub used: YangLeaf<u32>,
  pub reserved: YangLeaf<u32>,
  pub free: YangLeaf<u32>,
  pub utilization: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Power {
  pub current_draw: YangLeaf<f64>,
  pub limit: YangLeaf<f64>,
}

#[derive(Debug, YangContainer)]
pub struct PcieLink {
  pub current_gen: YangLeaf<u8>,
  pub max_gen: YangLeaf<u8>,
  pub current_width: YangLeaf<u8>,
  pub max_width: YangLeaf<u8>,
}

#[derive(Debug, YangContainer)]
pub struct Gpu {
  pub pci_bus_id: YangLeaf<String>,
  pub name: YangLeaf<String>,
  pub utilization: YangLeaf<u8>,
  pub temperature: YangLeaf<u8>,
  pub fan_speed: YangLeaf<u8>,
  pub memory: Memory,
  pub power: Power,
  pub pcie_link: PcieLink,
}

impl YangListContainer for Gpu {
  fn get_key(&self) -> &str { &self.pci_bus_id.0 }
}

#[derive(Debug, YangContainer)]
pub struct GpusOverview {
  pub driver_version: YangLeaf<String>,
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
        reserved: reserved.into(),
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
      Self { current_draw: current_draw.into(), limit: 130.0.into() }
    }

    pub fn sample_rtx_4090() -> Self {
      let current_draw = Normal::new(30.0, 5.0).unwrap().sample(&mut rand::rng());
      Self { current_draw: current_draw.into(), limit: 480.0.into() }
    }
  }

  impl Default for PcieLink {
    fn default() -> Self {
      Self {
        current_gen: 1.into(),
        max_gen: 4.into(),
        current_width: 4.into(),
        max_width: 16.into(),
      }
    }
  }

  impl Gpu {
    pub fn sample_rtx_4000_ada(pci_bus_id: &'static str) -> Self {
      let mut rng = rand::rng();

      let fan_speed = FAN_SPEED.sample(&mut rng) as u8;
      let temperature = TEMPERATURE.sample(&mut rng) as u8;

      Self {
        pci_bus_id: pci_bus_id.into(),
        name: "NVIDIA RTX 4000 Ada Generation".into(),
        fan_speed: fan_speed.into(),
        temperature: temperature.into(),
        utilization: 0.into(),
        pcie_link: PcieLink::default(),
        memory: Memory::rtx_4000_ada(),
        power: Power::rtx_4000_ada(),
      }
    }

    pub fn sample_rtx_4090(pci_bus_id: &'static str) -> Self {
      let mut rng = rand::rng();

      let fan_speed = FAN_SPEED.sample(&mut rng) as u8;
      let temperature = TEMPERATURE.sample(&mut rng) as u8;

      Self {
        pci_bus_id: pci_bus_id.into(),
        name: "NVIDIA GeForce RTX 4090".into(),
        fan_speed: fan_speed.into(),
        temperature: temperature.into(),
        utilization: 0.into(),
        pcie_link: PcieLink::default(),
        memory: Memory::rtx_4090(),
        power: Power::sample_rtx_4090(),
      }
    }
  }
}
