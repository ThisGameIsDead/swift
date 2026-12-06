// Preset-related shim. Swift keeps its own preset system in the C++ side;
// the only hook the ported proxy needs is a slot-name → UPK-slot-index
// resolver, which mirrors the mapping Rocket League's TAGame uses.

pub fn upk_slot_index_from_str(slot: &str) -> u8 {
    match slot.to_ascii_lowercase().as_str() {
        "body"            => 0,
        "skin" | "decal"  => 1,
        "wheels"          => 2,
        "boost"           => 3,
        "antenna"         => 4,
        "hat" | "topper"  => 5,
        "paintfinish"     => 6,
        "engine_audio"    => 9,
        "trail"           => 10,
        "goal_explosion"  => 11,
        "banner"          => 12,
        "avatar_border"   => 25,
        _                 => 0xFF,
    }
}
