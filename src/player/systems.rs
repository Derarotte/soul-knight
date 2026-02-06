//! 玩家系统

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use super::components::*;
use crate::components::*;
use crate::resources::InputBuffer;

/// 玩家Bundle - 用于组织玩家组件
#[derive(Bundle)]
pub struct PlayerBundle {
    pub player: Player,
    pub team: Team,
    pub name: Name,
    pub health: Health,
    pub armor: Armor,
    pub energy: Energy,
    pub speed: MovementSpeed,
    pub attack: Attack,
    pub stats: PlayerStats,
    pub controller: PlayerController,
    pub weapons: PlayerWeapons,
    pub facing: Facing,
}

/// 玩家物理Bundle
#[derive(Bundle)]
pub struct PlayerPhysicsBundle {
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub locked_axes: LockedAxes,
    pub velocity: Velocity,
    pub damping: Damping,
    pub gravity: GravityScale,
    pub collision_groups: CollisionGroups,
}

/// 生成玩家
pub fn spawn_player(mut commands: Commands) {
    info!("Spawning player");
    
    commands.spawn((
        PlayerBundle {
            player: Player,
            team: Team::Player,
            name: Name::new("Player"),
            health: Health::new(6.0),
            armor: Armor::new(6.0),
            energy: Energy::new(200.0, 10.0),
            speed: MovementSpeed(250.0),
            attack: Attack::new(5.0),
            stats: PlayerStats::default(),
            controller: PlayerController::default(),
            weapons: PlayerWeapons::default(),
            facing: Facing::default(),
        },
        Sprite {
            color: Color::srgb(0.3, 0.7, 1.0),
            custom_size: Some(Vec2::new(32.0, 32.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 10.0),
        PlayerPhysicsBundle {
            rigid_body: RigidBody::Dynamic,
            collider: Collider::ball(14.0),
            locked_axes: LockedAxes::ROTATION_LOCKED,
            velocity: Velocity::zero(),
            damping: Damping {
                linear_damping: 10.0,
                angular_damping: 1.0,
            },
            gravity: GravityScale(0.0),
            collision_groups: CollisionGroups::new(
                Group::from_bits_truncate(CollisionLayer::Player as u32),
                Group::from_bits_truncate(
                    CollisionLayer::Enemy as u32 
                    | CollisionLayer::EnemyBullet as u32 
                    | CollisionLayer::Wall as u32
                    | CollisionLayer::Pickup as u32
                ),
            ),
        },
    ));
}

/// 清理玩家
pub fn despawn_player(
    mut commands: Commands,
    player_query: Query<Entity, With<Player>>,
) {
    for entity in player_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// 处理玩家输入
pub fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut player_query: Query<&mut PlayerController, With<Player>>,
    mut input_buffer: ResMut<InputBuffer>,
) {
    let Ok(mut controller) = player_query.get_single_mut() else {
        return;
    };

    // 移动输入 (WASD)
    let mut movement = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        movement.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        movement.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        movement.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        movement.x += 1.0;
    }

    controller.move_input = movement.normalize_or_zero();
    input_buffer.movement = controller.move_input;

    // 射击输入
    controller.shooting = mouse_buttons.pressed(MouseButton::Left);
    input_buffer.shoot_pressed = controller.shooting;

    // 技能输入
    controller.skill_pressed = keyboard.just_pressed(KeyCode::Space);
    input_buffer.skill_pressed = controller.skill_pressed;

    // 闪避输入
    input_buffer.dodge_pressed = keyboard.just_pressed(KeyCode::ShiftLeft);
    
    // 交互输入
    input_buffer.interact_pressed = keyboard.just_pressed(KeyCode::KeyE);
}

/// 处理玩家移动
pub fn player_movement(
    mut player_query: Query<
        (&PlayerController, &MovementSpeed, &mut Velocity),
        With<Player>,
    >,
) {
    let Ok((controller, speed, mut velocity)) = player_query.get_single_mut() else {
        return;
    };

    velocity.linvel = controller.move_input * speed.0;
}

/// 处理玩家瞄准
pub fn player_aim(
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut player_query: Query<(&mut PlayerController, &mut Facing, &GlobalTransform), With<Player>>,
    mut input_buffer: ResMut<InputBuffer>,
) {
    let Ok((mut controller, mut facing, player_transform)) = player_query.get_single_mut() else {
        return;
    };
    
    let Ok(window) = window_query.get_single() else {
        return;
    };
    
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    // 获取鼠标世界坐标
    if let Some(cursor_pos) = window.cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok())
    {
        let player_pos = player_transform.translation().truncate();
        let direction = (cursor_pos - player_pos).normalize_or_zero();
        
        controller.aim_direction = direction;
        input_buffer.aim_direction = direction;
        
        // 更新朝向
        if direction.x.abs() > direction.y.abs() {
            *facing = if direction.x > 0.0 { Facing::Right } else { Facing::Left };
        } else {
            *facing = if direction.y > 0.0 { Facing::Up } else { Facing::Down };
        }
    }
}

/// 处理玩家无敌帧
pub fn player_invincibility(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Invincibility, &mut Sprite), With<Player>>,
) {
    for (entity, mut invincibility, mut sprite) in query.iter_mut() {
        invincibility.timer.tick(time.delta());
        
        // 闪烁效果
        let alpha = if (time.elapsed_secs() * 10.0).sin() > 0.0 { 1.0 } else { 0.5 };
        sprite.color = sprite.color.with_alpha(alpha);
        
        if invincibility.timer.finished() {
            commands.entity(entity).remove::<Invincibility>();
            sprite.color = sprite.color.with_alpha(1.0);
        }
    }
}

/// 玩家动画系统
pub fn player_animation(
    time: Res<Time>,
    mut query: Query<(&PlayerController, &Facing, &mut AnimationState, &mut Sprite), With<Player>>,
) {
    for (controller, _facing, mut anim_state, mut _sprite) in query.iter_mut() {
        anim_state.timer.tick(time.delta());
        
        if anim_state.timer.just_finished() {
            anim_state.current_frame = (anim_state.current_frame + 1) % anim_state.frame_count;
            
            // TODO: 更新精灵图集索引
            // 根据移动状态和朝向选择动画
            let _is_moving = controller.move_input.length_squared() > 0.01;
        }
    }
}
