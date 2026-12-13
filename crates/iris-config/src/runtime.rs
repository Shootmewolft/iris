use serde::{Deserialize, Serialize};

use crate::EngineConfig;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acceleration {
    #[default]
    Auto,
    Gpu,
    Cuda,
    Cpu,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuntimeSettings {
    pub acceleration: Acceleration,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_layers: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unload_after_min: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchParams {
    pub gpu_layers: u32,
    pub context_size: u32,
    pub threads: Option<u32>,
}

impl LaunchParams {
    pub const ALL_GPU_LAYERS: u32 = 999;
    pub const CPU_ONLY_GPU_LAYERS: u32 = 0;
}

pub const MIN_CONTEXT_SIZE: u32 = 512;
pub const MAX_CONTEXT_SIZE: u32 = 131_072;
pub const MAX_GPU_LAYERS: u32 = LaunchParams::ALL_GPU_LAYERS;
pub const MIN_THREADS: u32 = 1;
pub const MAX_THREADS: u32 = 256;
pub const MIN_TEMPERATURE: f64 = 0.0;
pub const MAX_TEMPERATURE: f64 = 2.0;
pub const MIN_UNLOAD_AFTER_MIN: u32 = 1;
pub const MAX_UNLOAD_AFTER_MIN: u32 = 1440;

impl RuntimeSettings {
    pub fn launch(&self, has_gpu: bool, configured: Option<&EngineConfig>) -> LaunchParams {
        let automatic_layers = configured.map_or(
            if has_gpu {
                LaunchParams::ALL_GPU_LAYERS
            } else {
                LaunchParams::CPU_ONLY_GPU_LAYERS
            },
            |engine| engine.gpu_layers,
        );
        let gpu_layers = match self.acceleration {
            Acceleration::Cpu => LaunchParams::CPU_ONLY_GPU_LAYERS,
            Acceleration::Gpu | Acceleration::Cuda => {
                self.gpu_layers.unwrap_or(LaunchParams::ALL_GPU_LAYERS)
            }
            Acceleration::Auto => self.gpu_layers.unwrap_or(automatic_layers),
        };
        let context_size = self.context_size.unwrap_or_else(|| {
            configured.map_or(EngineConfig::DEFAULT_CONTEXT_SIZE, |engine| {
                engine.context_size
            })
        });
        LaunchParams {
            gpu_layers,
            context_size,
            threads: self.threads,
        }
    }

    pub(crate) fn is_valid(&self) -> bool {
        within(self.gpu_layers, 0, MAX_GPU_LAYERS)
            && within(self.context_size, MIN_CONTEXT_SIZE, MAX_CONTEXT_SIZE)
            && within(self.threads, MIN_THREADS, MAX_THREADS)
            && within(
                self.unload_after_min,
                MIN_UNLOAD_AFTER_MIN,
                MAX_UNLOAD_AFTER_MIN,
            )
            && self.temperature.is_none_or(|temperature| {
                (MIN_TEMPERATURE..=MAX_TEMPERATURE).contains(&temperature)
            })
    }
}

fn within(value: Option<u32>, min: u32, max: u32) -> bool {
    value.is_none_or(|value| (min..=max).contains(&value))
}
