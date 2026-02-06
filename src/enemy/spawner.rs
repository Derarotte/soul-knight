//! 敌人生成器

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use super::components::*;
use crate::components::*;
use crate::resources::*;

/// 敌人Bundle
#[derive(Bundle)]
pub struct EnemyBundle {
    pub enemy: Enemy,
    pub enemy_type: EnemyType,
    pub team: Team,
    pub name: Name,
    pub health: Health,
    pub speed: MovementSpeed,
    pub attack: Attack,
    pub stats: EnemyStats,
    pub ai: EnemyAi,
    pub facing: Facing,
}

/// 敌人物理Bundle
#[derive(Bundle)]
pub struct EnemyPhysicsBundle {
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub locked_axes: LockedAxes,
    pub velocity: Velocity,
    pub damping: Damping,
    pub gravity: GravityScale,
    pub collision_groups: CollisionGroups,
}

/// 敌人生成器资源
#[derive(Resource, Debug, Default)]
pub struct EnemySpawner {
    /// 当前波次
    pub current_wave: u32,
    /// 每波敌人数量
    pub enemies_per_wave: u32,
    /// 波次间隔
    pub wave_interval: Timer,
}

/// 处理生成敌人事件
pub fn handle_spawn_events(
    mut commands: Commands,
    mut events: EventReader<SpawnEnemyEvent>,
) {
    for event in events.read() {
        spawn_enemy(&mut commands, event.enemy_type, event.position);
    }
}

/// 生成房间敌人
pub fn spawn_room_enemies(
    mut commands: Commands,
    game_config: Res<GameConfig>,
    mut current_room: ResMut<CurrentRoom>,
) {
    // 根据难度计算敌人数量
    let base_count = 3 + game_config.current_floor;
    let enemy_count = (base_count as f32 * game_config.difficulty_multiplier) as u32;

    // 计算生成位置
    let room_half_width = (game_config.room_size.x as f32 * game_config.tile_size) / 2.0 - 64.0;
    let room_half_height = (game_config.room_size.y as f32 * game_config.tile_size) / 2.0 - 64.0;

    for i in 0..enemy_count {
        // 简单的位置分布
        let angle = (i as f32 / enemy_count as f32) * std::f32::consts::TAU;
        let radius = room_half_width.min(room_half_height) * 0.6;
        let x = angle.cos() * radius;
        let y = angle.sin() * radius;

        let enemy_type = if i == 0 && game_config.current_floor > 2 {
            EnemyType::Elite
        } else if i % 3 == 0 {
            EnemyType::Ranged
        } else {
            EnemyType::Melee
        };

        spawn_enemy(&mut commands, enemy_type, Vec3::new(x, y, 5.0));
    }

    current_room.enemy_count = enemy_count;
    current_room.cleared = false;
}

/// 生成单个敌人
fn spawn_enemy(commands: &mut Commands, enemy_type: EnemyType, position: Vec3) {
    let (health, speed, attack, color) = match enemy_type {
        EnemyType::Minion => (3.0, 100.0, 1.0, Color::srgb(0.8, 0.3, 0.3)),
        EnemyType::Ranged => (2.0, 80.0, 2.0, Color::srgb(0.8, 0.6, 0.2)),
        EnemyType::Melee => (4.0, 120.0, 2.0, Color::srgb(0.6, 0.3, 0.3)),
        EnemyType::Elite => (10.0, 90.0, 4.0, Color::srgb(0.9, 0.2, 0.8)),
        EnemyType::Boss => (50.0, 60.0, 8.0, Color::srgb(0.9, 0.1, 0.1)),
    };

    let ai = match enemy_type {
        EnemyType::Ranged => EnemyAi {
            detection_range: 400.0,
            attack_range: 250.0,
            attack_cooldown: 2.0,
            ..default()
        },
        EnemyType::Melee => EnemyAi {
            detection_range: 200.0,
            attack_range: 40.0,
            attack_cooldown: 1.0,
            ..default()
        },
        EnemyType::Boss => EnemyAi {
            detection_range: 500.0,
            attack_range: 150.0,
            attack_cooldown: 3.0,
            ..default()
        },
        _ => EnemyAi::default(),
    };

    commands.spawn((
        EnemyBundle {
            enemy: Enemy,
            enemy_type,
            team: Team::Enemy,
            name: Name::new(format!("Enemy_{:?}", enemy_type)),
            health: Health::new(health),
            speed: MovementSpeed(speed),
            attack: Attack::new(attack),
            stats: EnemyStats::default(),
            ai,
            facing: Facing::default(),
        },
        Sprite {
            color,
            custom_size: Some(Vec2::new(28.0, 28.0)),
            ..default()
        },
        Transform::from_translation(position),
        EnemyPhysicsBundle {
            rigid_body: RigidBody::Dynamic,
            collider: Collider::ball(12.0),
            locked_axes: LockedAxes::ROTATION_LOCKED,
            velocity: Velocity::zero(),
            damping: Damping {
                linear_damping: 10.0,
                angular_damping: 1.0,
            },
            gravity: GravityScale(0.0),
            collision_groups: CollisionGroups::new(
                Group::from_bits_truncate(CollisionLayer::Enemy as u32),
                Group::from_bits_truncate(
                    CollisionLayer::Player as u32 
                    | CollisionLayer::PlayerBullet as u32 
                    | CollisionLayer::Wall as u32
                    | CollisionLayer::Enemy as u32
                ),
            ),
        },
    ));
}
