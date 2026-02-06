//! 子弹系统

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use super::components::*;
use crate::components::*;

/// 子弹标记组件
#[derive(Component, Debug)]
pub struct Bullet;

/// 子弹属性
#[derive(Component, Debug, Clone)]
pub struct BulletStats {
    pub damage: f32,
    pub speed: f32,
    pub pierce_remaining: u32,
    pub is_player_bullet: bool,
}

/// 子弹生命周期
#[derive(Component, Debug)]
pub struct BulletLifetime {
    pub timer: Timer,
}

impl Default for BulletLifetime {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(3.0, TimerMode::Once),
        }
    }
}

/// 子弹命中事件
#[derive(Event, Debug)]
pub struct BulletHitEvent {
    pub bullet: Entity,
    pub target: Entity,
    pub damage: f32,
    pub position: Vec3,
}

/// 处理射击事件，生成子弹
pub fn handle_shoot_events(
    mut commands: Commands,
    mut events: EventReader<ShootEvent>,
) {
    for event in events.read() {
        spawn_bullet(
            &mut commands,
            event.origin,
            event.direction,
            &event.weapon_stats,
            event.is_player,
        );
    }
}

/// 生成子弹
fn spawn_bullet(
    commands: &mut Commands,
    origin: Vec3,
    direction: Vec2,
    stats: &WeaponStats,
    is_player: bool,
) {
    let color = if is_player {
        Color::srgb(1.0, 1.0, 0.3)
    } else {
        Color::srgb(1.0, 0.3, 0.3)
    };

    let collision_mask = if is_player {
        CollisionLayer::Enemy as u32 | CollisionLayer::Wall as u32
    } else {
        CollisionLayer::Player as u32 | CollisionLayer::Wall as u32
    };

    let collision_group = if is_player {
        CollisionLayer::PlayerBullet as u32
    } else {
        CollisionLayer::EnemyBullet as u32
    };

    commands.spawn((
        // 标记
        Bullet,
        Name::new("Bullet"),
        // 属性
        BulletStats {
            damage: stats.damage,
            speed: stats.bullet_speed,
            pierce_remaining: stats.pierce,
            is_player_bullet: is_player,
        },
        BulletLifetime::default(),
        // 渲染
        Sprite {
            color,
            custom_size: Some(Vec2::new(8.0, 8.0)),
            ..default()
        },
        Transform::from_translation(origin + Vec3::new(direction.x, direction.y, 0.0) * 20.0),
        // 物理 - 使用Sensor而不是实体碰撞
        RigidBody::Dynamic,
        Collider::ball(4.0),
        Sensor,
        Velocity::linear(direction * stats.bullet_speed),
        GravityScale(0.0),
        ActiveEvents::COLLISION_EVENTS,
        // 碰撞组
        CollisionGroups::new(
            Group::from_bits_truncate(collision_group),
            Group::from_bits_truncate(collision_mask),
        ),
    ));
}

/// 子弹移动（由物理引擎处理，这里主要做方向保持）
pub fn bullet_movement(
    // 物理引擎自动处理移动
) {
    // 可以在这里添加特殊子弹行为，如追踪弹
}

/// 子弹生命周期
pub fn bullet_lifetime(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut BulletLifetime), With<Bullet>>,
) {
    for (entity, mut lifetime) in query.iter_mut() {
        lifetime.timer.tick(time.delta());
        
        if lifetime.timer.finished() {
            commands.entity(entity).despawn();
        }
    }
}
