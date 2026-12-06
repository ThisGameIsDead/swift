// Feature-flag shim. Swift has no remote feature-flag service: the flags
// the proxy queries are always on. The struct names match proxy.rs's call
// sites one-to-one.

use serde::{Deserialize, Serialize};

pub fn is_build_supported() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeatureFlags {
    pub camera_spoof: bool,
    pub rich_palette: bool,
    pub dynamic_logos: bool,
    pub blog_motd: bool,
    pub custom_decals: bool,
    pub avatar_borders: bool,
    pub boost_meters: bool,
    pub fake_ranks: bool,
    pub name_spoof: bool,
    pub credit_spoof: bool,
    pub tracker_overlay: bool,
    pub live_spawn: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            camera_spoof: false,
            rich_palette: false,
            dynamic_logos: false,
            blog_motd: false,
            custom_decals: false,
            avatar_borders: false,
            boost_meters: false,
            fake_ranks: false,
            name_spoof: false,
            credit_spoof: false,
            tracker_overlay: false,
            live_spawn: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FeatureSet {
    pub flags: FeatureFlags,
}

pub fn get_cached_features() -> FeatureSet {
    FeatureSet::default()
}
