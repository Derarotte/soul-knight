//! 碰撞处理系统

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use crate::components::*;
use crate::player::Player;
use crate::enemy::Enemy;
use crate::weapon::{Bullet, BulletStats, BulletHitEvent};

/// 处理碰撞事件
pub fn handle_collision_events(
    mut commands: Commands,
    mut collision_events: EventReader<CollisionEvent>,
    mut hit_events: EventWriter<BulletHitEvent>,
    bullet_query: Query<(&BulletStats, &Transform), With<Bullet>>,
    mut health_query: Query<&mut Health>,
    player_query: Query<Entity, With<Player>>,
    enemy_query: Query<Entity, With<Enemy>>,
) {
    for event in collision_events.read() {
        if let CollisionEvent::Started(entity1, entity2, _) = event {
            // 检查哪个是子弹
            let (bullet_entity, target_entity) = if bullet_query.get(*entity1).is_ok() {
                (*entity1, *entity2)
            } else if bullet_query.get(*entity2).is_ok() {
                (*entity2, *entity1)
            } else {
                continue;
            };

            if let Ok((bullet_stats, bullet_transform)) = bullet_query.get(bullet_entity) {
                // 检查目标是否是有效目标
                let is_player = player_query.get(target_entity).is_ok();
                let is_enemy = enemy_query.get(target_entity).is_ok();

                // 玩家子弹只打敌人，敌人子弹只打玩家
                let valid_hit = (bullet_stats.is_player_bullet && is_enemy) 
                             || (!bullet_stats.is_player_bullet && is_player);

                if valid_hit {
                    // 发送命中事件
                    hit_events.send(BulletHitEvent {
                        bullet: bullet_entity,
                        target: target_entity,
                        damage: bullet_stats.damage,
                        position: bullet_transform.translation,
                    });

                    // 应用伤害
                    if let Ok(mut health) = health_query.get_mut(target_entity) {
                        health.take_damage(bullet_stats.damage);
                    }

                    // 销毁子弹
                    commands.entity(bullet_entity).despawn();
                }
            }
        }
    }
}

/// 检测玩家与敌人的碰撞（接触伤害）
pub fn check_contact_damage(
    mut commands: Commands,
    player_query: Query<(Entity, &Transform), (With<Player>, Without<Invincibility>)>,
    enemy_query: Query<(&Transform, &Attack), With<Enemy>>,
    mut health_query: Query<&mut Health>,
) {
    let Ok((player_entity, player_transform)) = player_query.get_single() else {
        return;
    };

    for (enemy_transform, attack) in enemy_query.iter() {
        let distance = player_transform
            .translation
            .truncate()
            .distance(enemy_transform.translation.truncate());

        // 接触距离
        if distance < 30.0 {
            if let Ok(mut health) = health_query.get_mut(player_entity) {
                health.take_damage(attack.damage);
                info!("Player took {} contact damage", attack.damage);

                // 添加无敌帧
                commands.entity(player_entity).insert(Invincibility::new(1.0));
            }
            break;
        }
    }
}
