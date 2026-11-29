//! Settings (Options > Mods > Lights): one on/off switch each, read through the same spec that
//! registers it. Labels say what glows; no tooltips (as every other mod's settings).
use mod_api::{ClientHost, Registrar, SettingSpec, SettingValue};

pub(crate) const MOD_ID: &str = "lights";
pub(crate) const OTHER_PLAYERS: &str = "other_players";
pub(crate) const DROPPED_ITEMS: &str = "dropped_items";
pub(crate) const LIGHT_COLORS: &str = "light_colors";
pub(crate) const ENCHANTED_GLOW: &str = "enchanted_glow";
pub(crate) const ITEM_FRAMES: &str = "item_frames";

/// Each switch and its default. Tinted light and the enchanted halo are not Minecraft's own look,
/// so they start off.
pub(crate) const ALL: [(&str, bool); 5] =
    [(OTHER_PLAYERS, true), (DROPPED_ITEMS, true), (ITEM_FRAMES, true), (LIGHT_COLORS, false), (ENCHANTED_GLOW, false)];

fn spec(key: &str, default: bool) -> SettingSpec {
    SettingSpec::toggle(key, format!("lights.setting.{key}"), default)
}

pub(crate) fn register(r: &mut dyn Registrar) {
    for (key, default) in ALL {
        if let Err(e) = r.register_setting(spec(key, default)) {
            eprintln!("[lights] the setting {key}: {e:?}");
        }
    }
}

fn on(host: &dyn ClientHost, key: &str) -> bool {
    let default = ALL.iter().find(|(k, _)| *k == key).is_some_and(|(_, d)| *d);
    matches!(spec(key, default).read(host.setting(MOD_ID, key).as_deref()), SettingValue::Toggle(true))
}

pub(crate) fn other_players(host: &dyn ClientHost) -> bool {
    on(host, OTHER_PLAYERS)
}

pub(crate) fn dropped_items(host: &dyn ClientHost) -> bool {
    on(host, DROPPED_ITEMS)
}

pub(crate) fn light_colors(host: &dyn ClientHost) -> bool {
    on(host, LIGHT_COLORS)
}

pub(crate) fn enchanted_glow(host: &dyn ClientHost) -> bool {
    on(host, ENCHANTED_GLOW)
}

pub(crate) fn item_frames(host: &dyn ClientHost) -> bool {
    on(host, ITEM_FRAMES)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// English and Arabic hold the same keys: one label per switch, nothing else.
    #[test]
    fn every_switch_is_named_in_both_languages() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/lights/lang");
        let keys = |lang: &str| -> Vec<String> {
            let text = std::fs::read_to_string(root.join(format!("{lang}.json"))).unwrap();
            let mut k: Vec<String> =
                text.lines().filter_map(|l| l.trim().strip_prefix('"')?.split('"').next().map(str::to_owned)).collect();
            k.sort();
            k
        };
        let en = keys("en_us");
        assert_eq!(en, keys("ar_sa"));
        let wanted: Vec<String> = ALL.iter().map(|(key, _)| format!("lights.setting.{key}")).collect();
        let mut wanted = wanted;
        wanted.sort();
        assert_eq!(en, wanted, "exactly one label per switch");
    }

    /// Lights only paints a glow on the client: it never writes a block or the game's light level,
    /// so the darkness Map marks (where monsters spawn) stays true under a glow.
    #[test]
    fn the_glow_never_touches_the_world() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![dir.join("mixins/world_snapshot.rs")];
        files.extend(std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "rs")));
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            for word in ["ServerHost", "set_block", "place_block", "check_light", "relight", "LightLayer"] {
                assert!(!text.contains(word) || f.ends_with("settings.rs"), "{} uses {word}", f.display());
            }
        }
    }

    #[test]
    fn tint_and_halo_start_off() {
        assert!(ALL.contains(&(LIGHT_COLORS, false)) && ALL.contains(&(ENCHANTED_GLOW, false)));
    }
}
