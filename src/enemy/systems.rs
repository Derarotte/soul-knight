//! 敌人系统

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use super::components::*;
use crate::components::*;
use crate::player::Player;
use crate::resources::*;

/// 敌人移动系统
pub fn enemy_movement(
    mut enemy_query: Query<
        (&EnemyAi, &MovementSpeed, &mut Velocity, &Transform),
        With<Enemy>,
    >,
    player_query: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    for (ai, speed, mut velocity, transform) in enemy_query.iter_mut() {
        match ai.state {
            EnemyAiState::Chase => {
                let direction = (player_transform.translation - transform.translation)
                    .truncate()
                    .normalize_or_zero();
                velocity.linvel = direction * speed.0;
            }
            EnemyAiState::Flee => {
                let direction = (transform.translation - player_transform.translation)
                    .truncate()
                    .normalize_or_zero();
                velocity.linvel = direction * speed.0;
            }
            EnemyAiState::Stunned | EnemyAiState::Attack => {
                velocity.linvel = Vec2::ZERO;
            }
            _ => {
                // Idle 或 Patrol 状态下，可以添加巡逻逻辑
                velocity.linvel = Vec2::ZERO;
            }
        }
    }
}

/// 敌人攻击系统
pub fn enemy_attack(
    time: Res<Time>,
    mut enemy_query: Query<(&mut EnemyAi, &Transform, &Attack), With<Enemy>>,
    player_query: Query<&Transform, With<Player>>,
    // TODO: 添加子弹生成
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    for (mut ai, transform, _attack) in enemy_query.iter_mut() {
        ai.attack_timer.tick(time.delta());

        if ai.state == EnemyAiState::Attack && ai.attack_timer.finished() {
            let _direction = (player_transform.translation - transform.translation)
                .truncate()
                .normalize_or_zero();

            // TODO: 发射子弹或造成伤害
            
            ai.attack_timer.reset();
        }
    }
}

/// 敌人死亡检测
pub fn enemy_death_check(
    mut commands: Commands,
    mut death_events: EventWriter<EnemyDeathEvent>,
    mut game_stats: ResMut<GameStats>,
    mut current_room: ResMut<CurrentRoom>,
    query: Query<(Entity, &Health, &Transform, &EnemyType, &EnemyStats), With<Enemy>>,
) {
    for (entity, health, transform, enemy_type, stats) in query.iter() {
        if health.current <= 0.0 {
            // 发送死亡事件
            death_events.send(EnemyDeathEvent {
                entity,
                position: transform.translation,
                enemy_type: *enemy_type,
                coin_drop: stats.coin_drop,
            });

            // 更新统计
            game_stats.enemies_killed += 1;
            
            // 更新房间敌人计数
            if current_room.enemy_count > 0 {
                current_room.enemy_count -= 1;
            }

            // 移除实体
            commands.entity(entity).despawn_recursive();
        }
    }
}

/// 清理所有敌人
pub fn despawn_all_enemies(
    mut commands: Commands,
    query: Query<Entity, With<Enemy>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
