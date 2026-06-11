use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use yang_model::YangList;

use crate::gpus_overview::{BYTES_PER_MIB, result::GpuError};

const AMD_VENDOR_ID: &str = "0x1002";
const MICROWATTS_PER_WATT: u32 = 1_000_000;

use crate::model::{Generation, Gpu, GpusOverview, Memory, PciLocation, PcieLink, Power, Width};

// ── Static card info (discovered once at init) ───────────────────────────────

pub struct AmdCard {
  pub device_path: PathBuf,
  pub pci_address: String,
  pub pci_location: (u16, u8, u8, u8), // domain, bus, device, function
  pub name: String,
}

pub fn discover_cards() -> Result<Vec<AmdCard>, GpuError> {
  let entries = fs::read_dir("/sys/class/drm")
    .map_err(|e| io::Error::new(e.kind(), format!("/sys/class/drm: {e}")))?;

  let cards = entries
    .filter_map(|e| e.ok())
    .filter(|e| {
      let n = e.file_name();
      let s = n.to_string_lossy();
      s.starts_with("card") && s[4..].chars().all(|c| c.is_ascii_digit())
    })
    .filter_map(|e| {
      let device_path = e.path().join("device");
      if read_sysfs(&device_path.join("vendor"))?.as_str() != AMD_VENDOR_ID {
        return None;
      }
      let canonical = fs::canonicalize(&device_path).ok()?;
      let pci_address = canonical.file_name()?.to_string_lossy().into_owned();
      if !pci_address.contains(':') {
        return None;
      }
      let pci_location = parse_pci_address(&pci_address)?;
      let name = lookup_gpu_name(&device_path);
      Some(AmdCard { device_path, pci_address, pci_location, name })
    })
    .collect();

  Ok(cards)
}

// ── Dynamic metric reading ────────────────────────────────────────────────────

pub fn get_gpus_overview(cards: &[AmdCard]) -> Result<GpusOverview, GpuError> {
  let gpus = cards
    .iter()
    .map(|card| {
      let dev = &card.device_path;
      let hwmon = find_hwmon(dev);
      let (domain, bus, device, function) = card.pci_location;

      let total_bytes = read_sysfs_u64(&dev.join("mem_info_vram_total")).unwrap_or(0);
      let used_bytes = read_sysfs_u64(&dev.join("mem_info_vram_used")).unwrap_or(0);
      let total_mib = (total_bytes / BYTES_PER_MIB) as u32;
      let used_mib = (used_bytes / BYTES_PER_MIB) as u32;
      let free_mib = total_mib.saturating_sub(used_mib);
      let mem_util = read_sysfs_u64(&dev.join("mem_busy_percent"))
        .map(|v| v as u8)
        .unwrap_or_else(|| {
          if total_mib > 0 { (used_mib as u64 * 100 / total_mib as u64) as u8 } else { 0 }
        });

      let fan_speed = hwmon.as_ref().and_then(|h| {
        let rpm = read_sysfs_u64(&h.join("fan1_input"))?;
        let max = read_sysfs_u64(&h.join("fan1_max"))?;
        (rpm * 100).checked_div(max).map(|v| (v as u8).into())
      });

      let power_draw = hwmon
        .as_ref()
        .and_then(|h| {
          read_sysfs_u64(&h.join("power1_input"))
            .or_else(|| read_sysfs_u64(&h.join("power1_average")))
        })
        .map(|microwatts| microwatts as f64 / MICROWATTS_PER_WATT as f64)
        .unwrap_or(0.0);

      let power_limit = hwmon
        .as_ref()
        .and_then(|h| read_sysfs_u64(&h.join("power1_cap")))
        .map(|microwatts| (microwatts as f64 / MICROWATTS_PER_WATT as f64).into());

      Ok(Gpu {
        pci_address: card.pci_address.clone().into(),
        pci_location: PciLocation {
          domain: domain.into(),
          bus: bus.into(),
          device: device.into(),
          function: function.into(),
        },
        name: card.name.clone().into(),
        utilization: (read_sysfs_u64(&dev.join("gpu_busy_percent")).unwrap_or(0) as u8).into(),
        temperature: hwmon
          .as_ref()
          .and_then(|h| read_sysfs_u64(&h.join("temp1_input")))
          .map(|millideg| (millideg / 1_000) as u8)
          .unwrap_or(0)
          .into(),
        fan_speed,
        memory: Memory {
          total: total_mib.into(),
          used: used_mib.into(),
          reserved: None,
          free: free_mib.into(),
          utilization: mem_util.into(),
        },
        power: Power { current_draw: power_draw.into(), limit: power_limit },
        pcie_link: PcieLink {
          generation: Generation {
            current: read_pcie_gen(dev, "current_link_speed").unwrap_or(1).into(),
            max: read_pcie_gen(dev, "max_link_speed").unwrap_or(1).into(),
          },
          width: Width {
            current: read_sysfs_u64(&dev.join("current_link_width"))
              .map(|v| v as u8)
              .unwrap_or(1)
              .into(),
            max: read_sysfs_u64(&dev.join("max_link_width")).map(|v| v as u8).unwrap_or(1).into(),
          },
        },
      })
    })
    .collect::<Result<Vec<_>, GpuError>>()?;

  let driver_version = fs::read_to_string("/sys/module/amdgpu/version")
    .ok()
    .map(|s| s.trim().to_owned().into());

  Ok(GpusOverview {
    driver_version,
    count: (cards.len() as u8).into(),
    gpus: YangList { key_name: "pci_address", child_name: "gpu", children: gpus },
  })
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn read_sysfs(path: &Path) -> Option<String> {
  fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
}

fn read_sysfs_u64(path: &Path) -> Option<u64> {
  read_sysfs(path)?.parse().ok()
}

fn find_hwmon(device_path: &Path) -> Option<PathBuf> {
  fs::read_dir(device_path.join("hwmon"))
    .ok()?
    .filter_map(|e| e.ok())
    .find(|e| e.file_name().to_string_lossy().starts_with("hwmon"))
    .map(|e| e.path())
}

fn parse_pci_address(addr: &str) -> Option<(u16, u8, u8, u8)> {
  let (domain_str, rest) = addr.split_once(':')?;
  let (bus_str, dev_func) = rest.split_once(':')?;
  let (device_str, function_str) = dev_func.split_once('.')?;
  Some((
    u16::from_str_radix(domain_str, 16).ok()?,
    u8::from_str_radix(bus_str, 16).ok()?,
    u8::from_str_radix(device_str, 16).ok()?,
    u8::from_str_radix(function_str, 16).ok()?,
  ))
}

fn read_pcie_gen(device_path: &Path, filename: &str) -> Option<u8> {
  let s = read_sysfs(&device_path.join(filename))?;
  match s.split_whitespace().next()? {
    "2.5" => Some(1),
    "5.0" => Some(2),
    "8.0" => Some(3),
    "16.0" => Some(4),
    "32.0" => Some(5),
    "64.0" => Some(6),
    _ => None,
  }
}

fn lookup_gpu_name(device_path: &Path) -> String {
  let vendor_id = read_sysfs(&device_path.join("vendor"))
    .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok());
  let device_id = read_sysfs(&device_path.join("device"))
    .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok());

  match (vendor_id, device_id) {
    (Some(vid), Some(did)) => {
      lookup_pci_ids(vid, did).unwrap_or_else(|| format!("GPU {:04x}:{:04x}", vid, did))
    }
    _ => "Unknown GPU".to_owned(),
  }
}

fn lookup_pci_ids(vendor_id: u32, device_id: u32) -> Option<String> {
  let content = fs::read_to_string("/usr/share/hwdata/pci.ids").ok()?;
  let vendor_prefix = format!("{:04x}", vendor_id);
  let device_line_prefix = format!("\t{:04x}  ", device_id);

  let mut in_vendor = false;
  for line in content.lines() {
    if line.starts_with('#') || line.is_empty() {
      continue;
    }
    if !line.starts_with('\t') {
      in_vendor = line.starts_with(&vendor_prefix);
    } else if in_vendor
      && !line.starts_with("\t\t")
      && let Some(name) = line.strip_prefix(&device_line_prefix)
    {
      return Some(name.to_owned());
    }
  }
  None
}
