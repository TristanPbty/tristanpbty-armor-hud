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

        // 4 armor slots left of hotbar (visual like original). API only exposes chest armor.
        let slot = 18.0f32;
        let hotbar_w = 182.0f32;
        let hotbar_x = ((sw - hotbar_w) / 2.0).floor();
        let base_x = (hotbar_x - slot * 4.0 - 4.0).floor();
        let y = (sh - slot - 2.0).floor();

        for i in 0..4 {
            let x = base_x + (i as f32) * slot;
            let _ = draw.sprite("container/slot", [0.0, 0.0, 18.0, 18.0], [x, y, slot, slot], None);
        }

        // Chest armor is the only armor slot currently exposed by Horizon mod API.
        // Vanilla armor order: helmet, chest, leggings, boots -> we place chest in index 1.
        if let Some(chest) = host.local_chest_armor() {
            let x = base_x + slot; // chest slot position
            let _ = draw.item_stack(&chest, [x + 1.0, y + 1.0], 16.0);
            let dmg = chest.damage();
            if dmg > 0 {
                draw.text(&format!("-{}", dmg), [x + 1.0, y + 9.0], 0xFFFFCC66, true);
            }
        }
    }
}
