//! Holds for retail settings that break the picture above a level, and the
//! tree tessellation default. Adapted from larp-more-better v0.6.3
//! (`crates/larp-hle/src/settings.rs`, `clamp_ultra_setting`,
//! `effective_block_value`; GPL-3.0-or-later) via VGLALALA/vodka-rdna@c36dd0f.
//!
//! Each hold has a switch that lets the setting run as asked:
//!
//! | Setting | Held at | Why | Switch |
//! |---|---|---|---|
//! | `rt_directional_shadows` | Low | hair glows in sunlight above it | `LARP_RT_SUN_ABOVE_LOW=1` |
//! | `tree_quality`, `imposter_quality` | the title's own, unless the tree patch is in | trees vanish above it | `LARP_TREES_ABOVE_RETAIL=1` |
//! | `alpha_transmission` | the title's own | coloured noise on faces above it | `LARP_THIN_LIGHT_ABOVE_RETAIL=1` |
//! | `rt_local_shadows` | the title's own | blocky tiles from local lights above it | `LARP_RT_LOCAL_SHADOWS_ABOVE_RETAIL=1` |
//! | `tree_tessellation_enabled` | off unless set | flickering trees, heavy GPU load | set it `on` |
//! | `manual_mip_bias` | 0 under DLSS, FSR and XeSS, unless set | the title's own (Series S) shimmers under them | `LARP_TITLE_MIP_BIAS=1` |
//!
//! `LARP_ULTRA_HOLDS=0` turns every hold off at once. The tree hold is lifted
//! as well once `apps/larp`'s tree patch is in ([`trees_fixed`]), which goes in
//! at the start only where the settings ask for better trees than the title's.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Which holds are lifted (each `true` lets its setting run as asked).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Free {
    pub sun: bool,
    pub trees: bool,
    pub thin: bool,
    pub local: bool,
    pub tree_tessellation: bool,
}

impl Free {
    const ALL: Free = Free {
        sun: true,
        trees: true,
        thin: true,
        local: true,
        tree_tessellation: true,
    };

    /// `lifted`: `LARP_ULTRA_HOLDS` is off; `on` reads a switch.
    fn from(lifted: bool, on: impl Fn(&str) -> bool) -> Free {
        if lifted {
            return Free::ALL;
        }
        Free {
            sun: on("LARP_RT_SUN_ABOVE_LOW"),
            trees: on("LARP_TREES_ABOVE_RETAIL"),
            thin: on("LARP_THIN_LIGHT_ABOVE_RETAIL"),
            local: on("LARP_RT_LOCAL_SHADOWS_ABOVE_RETAIL"),
            tree_tessellation: false,
        }
    }
}

/// Set once `apps/larp`'s tree patch is in: trees no longer vanish above the
/// title's own quality.
static TREES_FIXED: AtomicBool = AtomicBool::new(false);

/// See [`TREES_FIXED`]. Called before the title runs.
pub(super) fn trees_fixed() {
    TREES_FIXED.store(true, Ordering::Release);
}

fn free() -> Free {
    static FREE: OnceLock<Free> = OnceLock::new();
    let mut free = *FREE.get_or_init(|| {
        let words = ["0", "off", "false", "no", "1", "on", "true", "yes"];
        let lifted = larp_core::switch::word("LARP_ULTRA_HOLDS", &words)
            .is_some_and(|w| matches!(w, "0" | "off" | "false" | "no"));
        let free = Free::from(lifted, larp_core::switch::on);
        if free == Free::ALL {
            println!("settings       the retail setting holds are off (LARP_ULTRA_HOLDS=0)");
        }
        free
    });
    free.trees |= TREES_FIXED.load(Ordering::Acquire);
    free
}

/// The value to put for `key`, given what we wrote (`None`: nothing of
/// ours) and the title's own; `None` leaves the block as it is.
pub(super) fn value(key: &str, written: Option<f64>, title: Option<f64>) -> Option<f64> {
    let free = free();
    // `LARP_ULTRA_HOLDS=0` lifts this hold as well, as it does every other.
    if free != Free::ALL && title_mip_bias_left_out(key, written, title, larp_gpu::dlss::leaves_out_mip_bias) {
        say(
            key,
            "manual_mip_bias held at 0 under DLSS, FSR and XeSS: the title's own sharpening by hand shimmers under them (LARP_TITLE_MIP_BIAS=1 keeps the title's)",
        );
        return Some(0.0);
    }
    value_with(key, written, title, free)
}

/// Whether the title's own sharpening of textures by hand (`manual_mip_bias`
/// below 0: -1.5 on Series S) is left out, where our upscalers work (`left_out`,
/// `larp_gpu::dlss::leaves_out_mip_bias`). A value the player gave stays.
fn title_mip_bias_left_out(key: &str, written: Option<f64>, title: Option<f64>, left_out: impl Fn() -> bool) -> bool {
    key == "manual_mip_bias" && written.is_none() && title.is_some_and(|t| t < 0.0) && left_out()
}

fn value_with(key: &str, written: Option<f64>, title: Option<f64>, free: Free) -> Option<f64> {
    let asked = written.or(title);
    let above_title = |w: Option<f64>| match (w, title) {
        (Some(w), Some(t)) if w > t => Some(t),
        _ => None,
    };
    let held = match key {
        "tree_tessellation_enabled" if !free.tree_tessellation && written.is_none() => Some((
            0.0,
            "tree_tessellation_enabled off unless set (it can flicker and adds heavy GPU load; set it on to use it)",
        )),
        "rt_directional_shadows" if !free.sun && asked.is_some_and(|v| v > 0.0) => Some((
            0.0,
            "rt_directional_shadows held at Low: above it hair glows in sunlight (LARP_RT_SUN_ABOVE_LOW=1 lets it run)",
        )),
        "tree_quality" | "imposter_quality" if !free.trees => above_title(written).map(|t| {
            (t, "tree_quality / imposter_quality held at the title's own until the next start: trees vanish above it without the patch made there (LARP_TREES_ABOVE_RETAIL=1 lets it run)")
        }),
        "alpha_transmission" if !free.thin => above_title(written).map(|t| {
            (t, "alpha_transmission held at the title's own: faces fill with coloured noise above it (LARP_THIN_LIGHT_ABOVE_RETAIL=1 lets it run)")
        }),
        "rt_local_shadows" if !free.local => above_title(written).map(|t| {
            (t, "rt_local_shadows held at the title's own: local lights cast blocky tiles above it (LARP_RT_LOCAL_SHADOWS_ABOVE_RETAIL=1 lets it run)")
        }),
        _ => None,
    };
    match held {
        Some((v, why)) => {
            say(key, why);
            Some(v)
        }
        None => written,
    }
}

/// Says each hold once a run.
fn say(key: &str, why: &str) {
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.iter().any(|k| k == key) {
        said.push(key.to_owned());
        println!("settings       {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::{Free, title_mip_bias_left_out, value_with};

    const HELD: Free = Free {
        sun: false,
        trees: false,
        thin: false,
        local: false,
        tree_tessellation: false,
    };

    #[test]
    fn retail_values_that_break_the_picture_are_held() {
        let v = |key, w, t| value_with(key, w, t, HELD);
        // Sun RT shadows: Low, whether ours or the title's asked for more.
        assert_eq!(v("rt_directional_shadows", Some(3.0), Some(0.0)), Some(0.0));
        assert_eq!(v("rt_directional_shadows", None, Some(2.0)), Some(0.0));
        assert_eq!(v("rt_directional_shadows", None, Some(0.0)), None);
        // The rest: never above the title's own, and only ours is held.
        for key in [
            "tree_quality",
            "imposter_quality",
            "alpha_transmission",
            "rt_local_shadows",
        ] {
            assert_eq!(v(key, Some(3.0), Some(1.0)), Some(1.0), "{key}");
            assert_eq!(v(key, Some(0.0), Some(1.0)), Some(0.0), "{key}");
            assert_eq!(v(key, None, Some(3.0)), None, "{key}");
        }
        // Tree tessellation: off unless set; a set value is kept.
        assert_eq!(v("tree_tessellation_enabled", None, Some(1.0)), Some(0.0));
        assert_eq!(
            v("tree_tessellation_enabled", Some(1.0), Some(0.0)),
            Some(1.0)
        );
        // Other settings pass, GI Ultra among them.
        assert_eq!(v("global_illumination_quality", None, Some(3.0)), None);
        assert_eq!(v("shadow_quality", Some(3.0), Some(1.0)), Some(3.0));
        assert_eq!(v("shadow_quality", None, Some(1.0)), None);
    }

    #[test]
    fn the_titles_sharpening_by_hand_goes_only_under_our_upscalers_and_never_the_players() {
        let left_out = |written, title, ours| title_mip_bias_left_out("manual_mip_bias", written, title, || ours);
        assert!(left_out(None, Some(-1.5), true)); // Series S
        assert!(!left_out(None, Some(-1.5), false)); // the title's own upscaler
        assert!(!left_out(None, Some(0.0), true)); // Series X
        assert!(!left_out(Some(-1.0), Some(-1.5), true)); // given by the player
        assert!(!left_out(None, None, true));
        assert!(!title_mip_bias_left_out("lod_scale", None, Some(-1.5), || true));
    }

    #[test]
    fn each_switch_lifts_its_hold() {
        let free = Free::from(false, |name| name == "LARP_RT_SUN_ABOVE_LOW");
        assert!(free.sun && !free.trees && !free.thin && !free.local);
        assert_eq!(
            value_with("rt_directional_shadows", Some(3.0), Some(0.0), free),
            Some(3.0)
        );
        assert_eq!(
            value_with("tree_quality", Some(3.0), Some(1.0), free),
            Some(1.0)
        );
        let all = Free::from(true, |_| false);
        assert_eq!(all, Free::ALL);
        assert_eq!(
            value_with("tree_tessellation_enabled", None, Some(1.0), all),
            None
        );
        assert_eq!(
            value_with("rt_local_shadows", Some(3.0), Some(1.0), all),
            Some(3.0)
        );
        assert_eq!(Free::from(false, |_| false), Free::default());
    }
}
