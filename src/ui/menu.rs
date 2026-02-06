//! 菜单系统

use bevy::prelude::*;

use super::components::*;
use crate::states::GameState;
use crate::game::FontAssets;

const NORMAL_BUTTON: Color = Color::srgb(0.2, 0.2, 0.3);
const HOVERED_BUTTON: Color = Color::srgb(0.3, 0.3, 0.5);
const PRESSED_BUTTON: Color = Color::srgb(0.4, 0.4, 0.6);

/// 生成主菜单
pub fn spawn_main_menu(mut commands: Commands, font_assets: Res<FontAssets>) {
    let font = font_assets.chinese_font.clone();
    
    commands
        .spawn((
            MainMenuRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.15)),
        ))
        .with_children(|parent| {
            // 标题
            parent.spawn((
                Text::new("元气骑士"),
                TextFont {
                    font: font.clone(),
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.8, 0.3)),
                Node {
                    margin: UiRect::bottom(Val::Px(50.0)),
                    ..default()
                },
            ));

            // 开始游戏按钮
            spawn_button(parent, "开始游戏", ButtonType::StartGame, font.clone());

            // 继续游戏按钮
            spawn_button(parent, "继续游戏", ButtonType::Continue, font.clone());

            // 设置按钮
            spawn_button(parent, "设置", ButtonType::Options, font.clone());

            // 退出按钮
            spawn_button(parent, "退出", ButtonType::Quit, font.clone());
        });

    info!("Main menu spawned");
}

/// 生成按钮
fn spawn_button(parent: &mut ChildBuilder, text: &str, button_type: ButtonType, font: Handle<Font>) {
    parent
        .spawn((
            button_type,
            Button,
            Node {
                width: Val::Px(250.0),
                height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(NORMAL_BUTTON),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(text),
                TextFont {
                    font,
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/// 主菜单交互
pub fn main_menu_interaction(
    mut interaction_query: Query<
        (&Interaction, &ButtonType, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, button_type, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                *color = PRESSED_BUTTON.into();
                match button_type {
                    ButtonType::StartGame => {
                        info!("Starting game...");
                        next_state.set(GameState::InGame);
                    }
                    ButtonType::Continue => {
                        info!("Continue game...");
                        // TODO: 加载存档
                        next_state.set(GameState::InGame);
                    }
                    ButtonType::Options => {
                        info!("Opening options...");
                        // TODO: 打开设置界面
                    }
                    ButtonType::Quit => {
                        info!("Quitting game...");
                        exit.send(AppExit::Success);
                    }
                    _ => {}
                }
            }
            Interaction::Hovered => {
                *color = HOVERED_BUTTON.into();
            }
            Interaction::None => {
                *color = NORMAL_BUTTON.into();
            }
        }
    }
}

/// 清理主菜单
pub fn cleanup_main_menu(
    mut commands: Commands,
    query: Query<Entity, With<MainMenuRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// 生成暂停菜单
pub fn spawn_pause_menu(mut commands: Commands, font_assets: Res<FontAssets>) {
    let font = font_assets.chinese_font.clone();
    
    commands
        .spawn((
            PauseMenuRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ))
        .with_children(|parent| {
            // 暂停标题
            parent.spawn((
                Text::new("暂停"),
                TextFont {
                    font: font.clone(),
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            // 继续按钮
            spawn_button(parent, "继续游戏", ButtonType::Resume, font.clone());

            // 返回主菜单
            spawn_button(parent, "返回主菜单", ButtonType::MainMenu, font.clone());
        });

    info!("Pause menu spawned");
}

/// 暂停菜单交互
pub fn pause_menu_interaction(
    mut interaction_query: Query<
        (&Interaction, &ButtonType, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (interaction, button_type, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                *color = PRESSED_BUTTON.into();
                match button_type {
                    ButtonType::Resume => {
                        info!("Resuming game...");
                        next_state.set(GameState::InGame);
                    }
                    ButtonType::MainMenu => {
                        info!("Returning to main menu...");
                        next_state.set(GameState::MainMenu);
                    }
                    _ => {}
                }
            }
            Interaction::Hovered => {
                *color = HOVERED_BUTTON.into();
            }
            Interaction::None => {
                *color = NORMAL_BUTTON.into();
            }
        }
    }
}

/// 清理暂停菜单
pub fn cleanup_pause_menu(
    mut commands: Commands,
    query: Query<Entity, With<PauseMenuRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
