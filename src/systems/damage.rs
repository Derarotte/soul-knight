//! 伤害系统

use bevy::prelude::*;

use crate::components::*;
use crate::resources::GameStats;

/// 伤害事件
#[derive(Event, Debug)]
pub struct DamageEvent {
    pub target: Entity,
    pub amount: f32,
    pub source: DamageSource,
    pub is_crit: bool,
}

/// 处理伤害事件
pub fn handle_damage_events(
    mut commands: Commands,
    mut events: EventReader<DamageEvent>,
    mut health_query: Query<(&mut Health, Option<&Armor>)>,
    mut game_stats: ResMut<GameStats>,
) {
    for event in events.read() {
        let Ok((mut health, armor)) = health_query.get_mut(event.target) else {
            continue;
        };

        let mut damage = event.amount;

        // 护甲减伤
        if let Some(armor) = armor {
            if armor.current > 0.0 {
                let armor_absorb = damage.min(armor.current);
                damage -= armor_absorb;
                // TODO: 减少护甲值
            }
        }

        // 暴击加成
        if event.is_crit {
            damage *= 1.5;
        }

        // 应用伤害
        let died = health.take_damage(damage);

        // 更新统计
        match event.source {
            DamageSource::Player => {
                game_stats.damage_dealt += damage;
            }
            DamageSource::Enemy | DamageSource::Environment => {
                game_stats.damage_taken += damage;
            }
        }

        // 如果目标死亡
        if died {
            // 实体销毁由各自的系统处理
            info!("Entity {:?} died from {:?}", event.target, event.source);
        }
    }
}
