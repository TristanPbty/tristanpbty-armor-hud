use mod_api::{self, ClientHost, Corner, Hooks, Registrar, RegistrationContext, RenderGuiPostEvent, SettingSpec};

pub const ID: &str = "tristanpbty_armor_hud";

pub fn settings() -> [SettingSpec; 2] {
    [
        SettingSpec::toggle("show_hud", "tristanpbty_armor_hud.setting.show_hud", true)
            .tooltip("tristanpbty_armor_hud.setting.show_hud.tooltip"),
        SettingSpec::toggle("show_selected", "tristanpbty_armor_hud.setting.show_selected", true)
            .tooltip("tristanpbty_armor_hud.setting.show_selected.tooltip"),
    ]
}
fn setting_bool(host: &dyn ClientHost, key: &str, default: bool) -> bool { host.setting_bool(key).unwrap_or(default) }

#[derive(Default)]
pub struct ArmorHudMod;

#[mod_api::horizon_mod]
impl Hooks for ArmorHudMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for s in settings() { let _ = r.register_setting(s); }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) || !setting_bool(host, "show_hud", true) { return; }
        if !host.native_corner_shown(Corner::BottomLeft) { return; }

        let mut lines: Vec<String> = Vec::new();
        lines.push("Armor HUD".to_string());
        if let Some(chest) = host.local_chest_armor() {
            let dmg = chest.damage();
            let count = chest.count();
            if dmg > 0 { lines.push(format!("Chest: equipped x{} (dmg {})", count, dmg)); }
            else { lines.push(format!("Chest: equipped x{}", count)); }
        } else {
            lines.push("Chest: (empty)".to_string());
        }
        if setting_bool(host, "show_selected", true) {
            let inv = host.local_inventory();
            let sel = host.local_selected_slot().unwrap_or(0) as usize;
            if let Some(inv) = inv {
                if let Some(Some(stack)) = inv.get(sel) {
                    let count = stack.count();
                    let dmg = stack.damage();
                    if dmg > 0 { lines.push(format!("Main[{}]: x{} (dmg {})", sel, count, dmg)); }
                    else { lines.push(format!("Main[{}]: x{}", sel, count)); }
                } else {
                    lines.push(format!("Main[{}]: (empty)", sel));
                }
            }
        }

        let draw = &mut *event.draw;
        let widest = lines.iter().map(|l| draw.text_width(l)).fold(0.0f32, f32::max);
        let pad = 3.0; let lh = 10.0;
        let w = widest + pad * 2.0; let h = lh * lines.len() as f32 + pad * 2.0;
        let (bx, by) = event.corners.place(Corner::BottomLeft, w, h);
        draw.fill([bx, by, w, h], 0x90000000);
        for (i, line) in lines.iter().enumerate() {
            let color = if i == 0 { 0xFFFFFFFF } else { 0xFFE6F0EA };
            draw.text(line, [bx + pad, by + pad + lh * i as f32], color, true);
        }
    }
}
