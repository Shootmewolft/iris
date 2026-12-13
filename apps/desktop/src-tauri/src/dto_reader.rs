use iris_config::{EngineConfig, EngineOrigin};
use iris_domain::models::ModelFormat;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum EngineDeviceDto {
    Gpu,
    Cpu,
}

const CPU_ONLY_LAYERS: u32 = 0;

pub fn catalog_device(format: ModelFormat, has_gpu: bool) -> EngineDeviceDto {
    match format {
        ModelFormat::Gguf if has_gpu => EngineDeviceDto::Gpu,
        ModelFormat::Gguf | ModelFormat::OpusMt => EngineDeviceDto::Cpu,
    }
}

pub fn configured_device(config: &EngineConfig) -> Option<EngineDeviceDto> {
    match config.origin {
        EngineOrigin::Sidecar if config.gpu_layers > CPU_ONLY_LAYERS => Some(EngineDeviceDto::Gpu),
        EngineOrigin::Sidecar => Some(EngineDeviceDto::Cpu),
        EngineOrigin::LmStudio | EngineOrigin::Ollama | EngineOrigin::Custom => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use iris_config::{EngineConfig, EngineOrigin, PromptStyle};
    use iris_domain::models::ModelFormat;

    use super::{EngineDeviceDto, catalog_device, configured_device};

    const SOME_LAYERS: u32 = 24;
    const CONTEXT: u32 = 4096;

    fn configured(origin: EngineOrigin, gpu_layers: u32) -> EngineConfig {
        EngineConfig {
            origin,
            base_url: None,
            model: "qwen-7b".to_owned(),
            gguf_path: Some(PathBuf::from("/models/qwen.gguf")),
            prompt_style: PromptStyle::Generic,
            gpu_layers,
            context_size: CONTEXT,
        }
    }

    #[test]
    fn catalog_gguf_runs_on_the_gpu_when_there_is_one() {
        assert_eq!(
            catalog_device(ModelFormat::Gguf, true),
            EngineDeviceDto::Gpu
        );
    }

    #[test]
    fn catalog_gguf_runs_on_the_cpu_without_a_gpu() {
        assert_eq!(
            catalog_device(ModelFormat::Gguf, false),
            EngineDeviceDto::Cpu
        );
    }

    #[test]
    fn opus_mt_always_runs_on_the_cpu() {
        assert_eq!(
            catalog_device(ModelFormat::OpusMt, true),
            EngineDeviceDto::Cpu
        );
    }

    #[test]
    fn configured_sidecar_with_gpu_layers_runs_on_the_gpu() {
        assert_eq!(
            configured_device(&configured(EngineOrigin::Sidecar, SOME_LAYERS)),
            Some(EngineDeviceDto::Gpu)
        );
    }

    #[test]
    fn configured_sidecar_without_gpu_layers_runs_on_the_cpu() {
        assert_eq!(
            configured_device(&configured(EngineOrigin::Sidecar, 0)),
            Some(EngineDeviceDto::Cpu)
        );
    }

    #[test]
    fn external_servers_have_no_known_device() {
        assert_eq!(
            configured_device(&configured(EngineOrigin::LmStudio, SOME_LAYERS)),
            None
        );
    }
}
