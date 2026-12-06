// Scope: TAGame.upk inspection/patching pieces required by the item
// spawner. Palette / decal / rich-palette helpers come along because the
// spawner path pulls them in; everything else sits outside this crate.
pub mod crypto;
pub mod parser;
pub mod compression;
pub mod nametable;
pub mod palette;
pub mod legacy_swapper;
pub mod swapper;
pub mod rlim_engine;

pub use swapper::{
    TagameSwapItem, TagameSwapperStatus, TagameSwapError, ensure_projectx_patched,
    is_projectx_file_patched, is_tagame_file_crash_patched, tagame_has_rlim_patch,
    TagameSwapItem as SwapItem, TagameSwapperStatus as SwapperStatus, TagameSwapError as SwapError,
};
pub use rlim_engine::{
    RlimMasterConfig, RlimEngineStatus, RlimUnderglowConfig, RlimCamberConfig,
    RlimLightingConfig, RlimHudConfig, RlimFreeplayConfig, RlimInstantConfig,
    RlimWireConfig, RlimPrivacyConfig, RlimBridgeTimerConfig, ColorRgba, apply_rlim_suite,
};

