mod http;

pub mod discovery;
pub mod on_demand;
pub mod openai;
pub mod opus_mt;
pub mod prompt;
pub mod sidecar;

pub use discovery::{DiscoveredServer, LocalProvider, discover_local_engines};
pub use openai::{OpenAiCompatibleEngine, OpenAiEngineConfig};
pub use opus_mt::{OpusMtEngine, OpusMtError};
pub use prompt::PromptProfile;
pub use sidecar::{LlamaSidecar, SidecarConfig, SidecarError};
