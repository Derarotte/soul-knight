//! 游戏HUD

use bevy::prelude::*;

use super::components::*;
use crate::player::Player;
use crate::components::*;
use crate::game::FontAssets;

/// 生成HUD
pub fn spawn_hud(mut commands: Commands, font_assets: Res<FontAssets>) {
    let font = font_assets.chinese_font.clone();
    
    commands
        .spawn((
            HudRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
        ))
        .with_children(|parent| {
            // 顶部状态栏
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(60.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .with_children(|top_bar| {
                    // 左侧：血条和护甲
                    top_bar
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|left| {
                            // 血条容器
                            left.spawn(Node {
                                width: Val::Px(200.0),
                                height: Val::Px(20.0),
                                ..default()
                            })
                            .with_children(|health_container| {
                                // 血条背景
                                health_container.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        position_type: PositionType::Absolute,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.2, 0.0, 0.0, 0.8)),
                                ));
                                // 血条前景
                                health_container.spawn((
                                    HealthBar,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        position_type: PositionType::Absolute,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
                                ));
                            });

                            // 护甲条容器
                            left.spawn(Node {
                                width: Val::Px(200.0),
                                height: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|armor_container| {
                                armor_container.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        position_type: PositionType::Absolute,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.1, 0.1, 0.2, 0.8)),
                                ));
                                armor_container.spawn((
                                    ArmorBar,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        position_type: PositionType::Absolute,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.3, 0.5, 0.9)),
                                ));
                            });
                        });

                    // 右侧：弹药显示
                    top_bar.spawn((
                        AmmoDisplay,
                        Text::new("10 / 10"),
                        TextFont {
                            font: font.clone(),
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // 底部：能量条
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|bottom| {
                    bottom.spawn(Node {
                        width: Val::Px(300.0),
                        height: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|energy_container| {
                        energy_container.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.1, 0.2, 0.8)),
                        ));
                        energy_container.spawn((
                            EnergyBar,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                        ));
                    });
                });
        });

    info!("HUD spawned");
}

/// 更新血条
pub fn update_health_bar(
    player_query: Query<&Health, With<Player>>,
    mut bar_query: Query<&mut Node, With<HealthBar>>,
) {
    let Ok(health) = player_query.get_single() else {
        return;
    };

    for mut node in bar_query.iter_mut() {
        node.width = Val::Percent(health.percentage() * 100.0);
    }
}

/// 更新能量条
pub fn update_energy_bar(
    player_query: Query<&Energy, With<Player>>,
    mut bar_query: Query<&mut Node, With<EnergyBar>>,
) {
    let Ok(energy) = player_query.get_single() else {
        return;
    };

    for mut node in bar_query.iter_mut() {
        let percentage = energy.current / energy.max;
        node.width = Val::Percent(percentage * 100.0);
    }
}

/// 更新弹药显示
pub fn update_ammo_display(
    // TODO: 连接武器系统
    mut _query: Query<&mut Text, With<AmmoDisplay>>,
) {
    // 暂时不更新
}

/// 清理HUD
pub fn cleanup_hud(
    mut commands: Commands,
    query: Query<Entity, With<HudRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
