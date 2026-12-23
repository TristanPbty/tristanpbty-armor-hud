use mod_api::{self, ClientHost, Hooks, Registrar, RegistrationContext, RenderGuiPostEvent, SettingSpec};

pub const ID: &str = "tristanpbty_armor_hud";

pub fn settings() -> [SettingSpec; 1] {
    [SettingSpec::toggle("enabled", "tristanpbty_armor_hud.setting.enabled", true)
        .tooltip("tristanpbty_armor_hud.setting.enabled.tooltip")]
}

#[derive(Default)]
pub struct ArmorHudMod;

#[mod_api::horizon_mod]
impl Hooks for ArmorHudMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for s in settings() { let _ = r.register_setting(s); }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) { return; }
        if !host.setting_bool("enabled").unwrap_or(true) { return; }

        let draw = &mut *event.draw;
        let [sw, sh] = draw.size();

        // 4 hotbar-style slots left of hotbar.
        let slot_w = 20.0f32;
        let slot_h = 22.0f32;
        let hotbar_w = 182.0f32;
        let hotbar_x = ((sw - hotbar_w) / 2.0).floor();
        let base_x = (hotbar_x - (slot_w * 4.0) - 2.0).max(0.0).floor();
        let y = (sh - slot_h).max(0.0).floor();

        for i in 0..4 {
            let x = base_x + (i as f32) * slot_w;
            let ok = draw.sprite("hud/hotbar", [i as f32 * 20.0, 0.0, 20.0, 22.0], [x, y, slot_w, slot_h], None);
            if !ok {
                draw.fill([x + 1.0, y + 1.0, 18.0, 18.0], 0x66000000);
                draw.fill([x + 1.0, y + 1.0, 18.0, 1.0], 0xAA3A3A3A);
                draw.fill([x + 1.0, y + 18.0, 18.0, 1.0], 0xAAB0B0B0);
            }
        }

        // Only chest armor is exposed by Horizon native mod API.
        if let Some(chest) = host.local_chest_armor() {
            let x = base_x + slot_w; // chest position (2nd slot)
            let _ = draw.item_stack(&chest, [x + 2.0, y + 3.0], 16.0);
        }
    }
}
