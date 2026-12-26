#[cfg(test)]
mod burning;
mod card;
mod cmd;
#[cfg(test)]
mod diff;
#[cfg(test)]
mod every;
#[cfg(test)]
mod list;
mod make;
mod memory;
#[cfg(test)]
mod outdoors;
mod rays;
#[cfg(test)]
mod scenes;
#[cfg(test)]
mod shapes;
#[cfg(test)]
mod stage;
#[cfg_attr(not(test), allow(dead_code))]
mod state;
mod strict;
mod submit;
mod table;
#[cfg(test)]
mod weak;

use anyhow::Result;
use skald_gpu::Gpu;
use std::sync::Arc;
#[cfg(test)]
use {
    skald_files::Workspace,
    skald_gpu::ShaderPaths,
    std::{
        path::{Path, PathBuf},
        sync::OnceLock,
    },
};

fn on_paper(plays: Option<&str>) -> Result<Arc<Gpu>> {
    let entry = unsafe { ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: table::of_instance }) };
    match plays {
        Some(card) => Gpu::played(entry, card),
        None => Gpu::on(entry, None, false, &mut []),
    }
}
#[cfg(feature = "paper")]
pub fn paper(weak: bool) -> Result<Arc<Gpu>> {
    {
        let mut s = state::state();
        (s.quiet, s.weak) = (true, weak);
    }
    on_paper(None)
}

#[cfg(test)]
fn engine() -> Workspace {
    Workspace::flat(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Host {
    Strong,
    Weak,
    Intel,
    Plays(&'static str),
}
#[cfg(test)]
fn gpu(host: Host) -> Result<Arc<Gpu>> {
    let (weak, intel) = (matches!(host, Host::Weak | Host::Intel), host == Host::Intel);
    *state::state() = state::State { weak, intel, ..Default::default() };
    let gpu = on_paper(if let Host::Plays(card) = host { Some(card) } else { None })?;
    state::state().gpu = Arc::downgrade(&gpu);
    Ok(gpu)
}
#[cfg(test)]
fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("skald_paper_{}", std::process::id()))
}
#[cfg(test)]
fn shaders() -> Result<ShaderPaths> {
    static READY: OnceLock<Result<ShaderPaths, String>> = OnceLock::new();
    let make = || {
        let to = folder();
        let paths = ShaderPaths {
            own: Default::default(),
            src: engine().engine("shaders"),
            ready: to.join("ready"),
            spirv: to.join("spirv"),
            driver: to.join("driver"),
            slangc: "slangc".into(),
            blank: false,
        };
        paths.stand_ins().map(|_| paths).map_err(|e| format!("{e:#}"))
    };
    READY.get_or_init(make).clone().map_err(anyhow::Error::msg)
}
