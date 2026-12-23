use mod_api::{self, ClientHost, Hooks, Registrar, RegistrationContext, RenderGuiPostEvent, SettingSpec};

pub const ID: &str = "tristanpbty_armor_hud";

pub fn settings() -> [SettingSpec; 1] {
    [SettingSpec::toggle("enabled", "tristanpbty_armor_hud.setting.enabled", true)
        .tooltip("tristanpbty_armor_hud.setting.enabled.tooltip")]
}
fn on(host: &dyn ClientHost) -> bool { host.on(ID) && host.setting_bool("enabled").unwrap_or(true) }

#[derive(Default)]
pub struct ArmorHudMod;

#[mod_api::horizon_mod]
impl Hooks for ArmorHudMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for s in settings() { let _ = r.register_setting(s); }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !on(host) { return; }
        let draw = &mut *event.draw;
        let [sw, sh] = draw.size();

        // Draw 4 hotbar-style slots left of hotbar using hud/hotbar texture so resource packs apply.
        let slot_w = 20.0f32;
        let slot_h = 22.0f32;
        let hotbar_w = 182.0f32;
        let hotbar_x = ((sw - hotbar_w) / 2.0).floor();
        let base_x = (hotbar_x - slot_w * 4.0 - 2.0).floor();
        let y = (sh - slot_h).floor();

        for i in 0..4 {
            let x = base_x + (i as f32) * slot_w;
            // Use hotbar sprite segments (20x22 each) so texture packs affect it.
            // Fallback: if sprite draw fails, draw a simple translucent box.
            let ok = draw.sprite("hud/hotbar", [i as f32 * 20.0, 0.0, 20.0, 22.0], [x, y, slot_w, slot_h], None);
            if !ok {
                draw.fill([x, y, slot_w, slot_h], 0x88000000);
            }
        }

        // Chest armor only (Horizon mod API currently exposes only chest armor).
        if let Some(chest) = host.local_chest_armor() {
            let x = base_x + slot_w; // 2nd slot
            let _ = draw.item_stack(&chest, [x + 2.0, y + 3.0], 16.0);
            let dmg = chest.damage();
            if dmg > 0 {
                draw.text(&format!("-{}", dmg), [x + 2.0, y + 11.0], 0xFFFFCC66, true);
            }
        }
    }
}
