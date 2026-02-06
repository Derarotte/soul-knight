//! 武器系统

use bevy::prelude::*;

use super::components::*;

/// 武器冷却更新
pub fn weapon_cooldown(
    time: Res<Time>,
    mut query: Query<(&mut WeaponCooldown, &mut WeaponStats), With<Weapon>>,
) {
    for (mut cooldown, mut stats) in query.iter_mut() {
        cooldown.timer.tick(time.delta());
        
        if cooldown.reloading {
            cooldown.reload_timer.tick(time.delta());
            
            if cooldown.reload_timer.finished() {
                stats.current_ammo = stats.magazine_size;
                cooldown.reloading = false;
            }
        }
    }
}
