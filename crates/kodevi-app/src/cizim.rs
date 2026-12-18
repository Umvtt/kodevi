//! Which graphics adapters this computer has (round 41).
//!
//! On a PC with no real graphics card, or with no driver for it, Windows
//! offers only its software stand-in (WARP, "Microsoft Basic Render
//! Driver"). wgpu then draws on the processor anyway. `kodevi
//! --cizim-denetimi` lists what wgpu sees, so the installer job can time
//! the check and see what the GitHub runner offers. Nothing changes how
//! Kodevi draws yet.

use std::process::ExitCode;
use std::time::Instant;

use iced::wgpu;

/// What the adapters add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// No adapter at all: iced already falls back to its software renderer.
    None,
    /// Every adapter is a software stand-in that draws on the processor.
    OnlySoftware,
    /// At least one real graphics adapter.
    Card,
}

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::None => "yok",
            Verdict::OnlySoftware => "yalniz-yazilim",
            Verdict::Card => "kart",
        }
    }
}

pub fn verdict(types: impl IntoIterator<Item = wgpu::DeviceType>) -> Verdict {
    let mut seen = false;
    for kind in types {
        if kind != wgpu::DeviceType::Cpu {
            return Verdict::Card;
        }
        seen = true;
    }
    if seen {
        Verdict::OnlySoftware
    } else {
        Verdict::None
    }
}

/// The adapters wgpu finds with these backends, as short descriptions.
fn adapters(backends: wgpu::Backends) -> (Verdict, Vec<String>) {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends,
        ..Default::default()
    });
    let infos: Vec<wgpu::AdapterInfo> = instance
        .enumerate_adapters(backends)
        .iter()
        .map(wgpu::Adapter::get_info)
        .collect();
    let described = infos
        .iter()
        .map(|info| format!("{} ({:?}, {:?})", info.name, info.device_type, info.backend))
        .collect();
    (
        verdict(infos.iter().map(|info| info.device_type)),
        described,
    )
}

/// `kodevi --cizim-denetimi`: one line per set of backends, with the time
/// the check took.
pub fn report() -> ExitCode {
    #[cfg(windows)]
    let own = ("dx12", wgpu::Backends::DX12);
    #[cfg(not(windows))]
    let own = ("vulkan", wgpu::Backends::VULKAN);
    for (name, backends) in [own, ("hepsi", wgpu::Backends::all())] {
        let started = Instant::now();
        let (verdict, found) = adapters(backends);
        println!(
            "{name}: {} in {} ms: {}",
            verdict.key(),
            started.elapsed().as_millis(),
            if found.is_empty() {
                "no adapter".to_string()
            } else {
                found.join("; ")
            }
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::DeviceType::*;

    #[test]
    fn only_software_needs_every_adapter_to_be_a_software_one() {
        assert_eq!(verdict([]), Verdict::None);
        assert_eq!(verdict([Cpu]), Verdict::OnlySoftware);
        assert_eq!(verdict([Cpu, Cpu]), Verdict::OnlySoftware);
        assert_eq!(verdict([Cpu, IntegratedGpu]), Verdict::Card);
        assert_eq!(verdict([DiscreteGpu, Cpu]), Verdict::Card);
        assert_eq!(verdict([Other]), Verdict::Card);
        assert_eq!(verdict([VirtualGpu]), Verdict::Card);
    }
}
