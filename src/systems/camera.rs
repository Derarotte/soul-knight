//! 相机系统

use bevy::prelude::*;

use crate::player::Player;

/// 相机跟随玩家
pub fn camera_follow_player(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
    time: Res<Time>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    for mut camera_transform in camera_query.iter_mut() {
        let target = player_transform.translation.truncate().extend(camera_transform.translation.z);
        let current = camera_transform.translation;
        
        // 平滑跟随
        let smoothing = 5.0;
        camera_transform.translation = current.lerp(target, smoothing * time.delta_secs());
    }
}
