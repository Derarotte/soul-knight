//! 敌人AI系统

use bevy::prelude::*;

use super::components::*;
use crate::player::Player;

/// 更新敌人AI状态
pub fn enemy_ai_update(
    mut enemy_query: Query<(&mut EnemyAi, &Transform), With<Enemy>>,
    player_query: Query<(Entity, &Transform), With<Player>>,
) {
    let Ok((player_entity, player_transform)) = player_query.get_single() else {
        // 没有玩家时，所有敌人进入idle状态
        for (mut ai, _) in enemy_query.iter_mut() {
            ai.state = EnemyAiState::Idle;
            ai.target = None;
        }
        return;
    };

    for (mut ai, transform) in enemy_query.iter_mut() {
        let distance = transform
            .translation
            .truncate()
            .distance(player_transform.translation.truncate());

        // 状态机逻辑
        ai.state = if distance <= ai.attack_range {
            ai.target = Some(player_entity);
            EnemyAiState::Attack
        } else if distance <= ai.detection_range {
            ai.target = Some(player_entity);
            EnemyAiState::Chase
        } else {
            ai.target = None;
            EnemyAiState::Idle
        };
    }
}
