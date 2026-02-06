//! 地牢生成器

use bevy::prelude::*;
use rand::prelude::*;

use super::room::*;
use super::tile::*;
use crate::resources::*;

/// 地牢数据
#[derive(Resource, Debug, Default)]
pub struct DungeonData {
    /// 房间列表
    pub rooms: Vec<RoomData>,
    /// 当前房间索引
    pub current_room_index: usize,
    /// 随机种子
    pub seed: u64,
}

/// 房间数据
#[derive(Debug, Clone)]
pub struct RoomData {
    pub id: u32,
    pub room_type: RoomType,
    pub position: IVec2,
    pub connections: Vec<Direction>,
    pub cleared: bool,
}

/// 方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn opposite(&self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

    pub fn to_vec2(&self) -> Vec2 {
        match self {
            Direction::North => Vec2::new(0.0, 1.0),
            Direction::South => Vec2::new(0.0, -1.0),
            Direction::East => Vec2::new(1.0, 0.0),
            Direction::West => Vec2::new(-1.0, 0.0),
        }
    }
}

/// 生成地牢
pub fn generate_dungeon(
    mut commands: Commands,
    game_config: Res<GameConfig>,
    mut dungeon_data: ResMut<DungeonData>,
    mut current_room: ResMut<CurrentRoom>,
) {
    info!("Generating dungeon for floor {}", game_config.current_floor);

    // 设置随机种子
    let seed = rand::random::<u64>();
    dungeon_data.seed = seed;
    let mut rng = StdRng::seed_from_u64(seed);

    // 计算房间数量
    let room_count = 5 + game_config.current_floor as usize * 2;

    // 生成房间布局
    let mut rooms = Vec::new();
    let mut occupied = std::collections::HashSet::new();

    // 起始房间
    rooms.push(RoomData {
        id: 0,
        room_type: RoomType::Start,
        position: IVec2::ZERO,
        connections: Vec::new(),
        cleared: true,
    });
    occupied.insert(IVec2::ZERO);

    // 生成其他房间
    let directions = [Direction::North, Direction::South, Direction::East, Direction::West];

    for i in 1..room_count {
        // 从已有房间扩展
        let parent_idx = rng.gen_range(0..rooms.len());
        let parent_pos = rooms[parent_idx].position;

        // 尝试找到空位置
        let mut found = false;
        let mut shuffled_dirs = directions.to_vec();
        shuffled_dirs.shuffle(&mut rng);

        for dir in shuffled_dirs {
            let offset = match dir {
                Direction::North => IVec2::new(0, 1),
                Direction::South => IVec2::new(0, -1),
                Direction::East => IVec2::new(1, 0),
                Direction::West => IVec2::new(-1, 0),
            };
            let new_pos = parent_pos + offset;

            if !occupied.contains(&new_pos) {
                // 确定房间类型
                let room_type = if i == room_count - 1 {
                    RoomType::Boss
                } else if rng.gen_bool(0.15) {
                    RoomType::Treasure
                } else if rng.gen_bool(0.1) {
                    RoomType::Shop
                } else {
                    RoomType::Normal
                };

                rooms.push(RoomData {
                    id: i as u32,
                    room_type,
                    position: new_pos,
                    connections: vec![dir.opposite()],
                    cleared: false,
                });

                // 更新父房间连接
                rooms[parent_idx].connections.push(dir);

                occupied.insert(new_pos);
                found = true;
                break;
            }
        }

        if !found {
            // 如果找不到位置，跳过
            continue;
        }
    }

    dungeon_data.rooms = rooms;
    dungeon_data.current_room_index = 0;

    // 设置当前房间
    current_room.id = 0;
    current_room.room_type = RoomType::Start;
    current_room.cleared = true;
    current_room.enemy_count = 0;

    // 生成起始房间的地形
    spawn_room_tiles(&mut commands, &game_config, RoomType::Start);

    info!("Dungeon generated with {} rooms", dungeon_data.rooms.len());
}

/// 生成房间地形
pub fn spawn_room_tiles(
    commands: &mut Commands,
    config: &GameConfig,
    _room_type: RoomType,
) {
    let half_width = config.room_size.x as f32 / 2.0;
    let half_height = config.room_size.y as f32 / 2.0;

    // 生成地板
    for x in 0..config.room_size.x {
        for y in 0..config.room_size.y {
            let is_wall = x == 0 || x == config.room_size.x - 1 
                       || y == 0 || y == config.room_size.y - 1;

            let world_x = (x as f32 - half_width + 0.5) * config.tile_size;
            let world_y = (y as f32 - half_height + 0.5) * config.tile_size;

            let color = if is_wall {
                Color::srgb(0.3, 0.3, 0.35)
            } else {
                Color::srgb(0.15, 0.15, 0.2)
            };

            let tile_type = if is_wall { TileType::Wall } else { TileType::Floor };

            let mut entity = commands.spawn((
                Tile,
                tile_type,
                Sprite {
                    color,
                    custom_size: Some(Vec2::splat(config.tile_size)),
                    ..default()
                },
                Transform::from_xyz(world_x, world_y, 0.0),
            ));

            // 墙壁添加碰撞体
            if is_wall {
                entity.insert((
                    bevy_rapier2d::prelude::RigidBody::Fixed,
                    bevy_rapier2d::prelude::Collider::cuboid(config.tile_size / 2.0, config.tile_size / 2.0),
                    bevy_rapier2d::prelude::CollisionGroups::new(
                        bevy_rapier2d::prelude::Group::from_bits_truncate(
                            crate::components::CollisionLayer::Wall as u32
                        ),
                        bevy_rapier2d::prelude::Group::all(),
                    ),
                ));
            }
        }
    }
}

/// 检查房间是否清理完成
pub fn check_room_cleared(
    mut current_room: ResMut<CurrentRoom>,
    mut next_state: ResMut<NextState<crate::states::InGameState>>,
) {
    if !current_room.cleared && current_room.enemy_count == 0 {
        current_room.cleared = true;
        next_state.set(crate::states::InGameState::RoomCleared);
        info!("Room cleared!");
    }
}

/// 处理房间过渡
pub fn handle_room_transition(
    // TODO: 实现房间切换逻辑
) {
}

/// 清理地牢
pub fn cleanup_dungeon(
    mut commands: Commands,
    tiles: Query<Entity, With<Tile>>,
) {
    for entity in tiles.iter() {
        commands.entity(entity).despawn();
    }
}
