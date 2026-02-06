//! UI组件

use bevy::prelude::*;

/// 主菜单根节点标记
#[derive(Component, Debug)]
pub struct MainMenuRoot;

/// 暂停菜单根节点标记
#[derive(Component, Debug)]
pub struct PauseMenuRoot;

/// HUD根节点标记
#[derive(Component, Debug)]
pub struct HudRoot;

/// 血条组件
#[derive(Component, Debug)]
pub struct HealthBar;

/// 护甲条组件
#[derive(Component, Debug)]
pub struct ArmorBar;

/// 能量条组件
#[derive(Component, Debug)]
pub struct EnergyBar;

/// 弹药显示组件
#[derive(Component, Debug)]
pub struct AmmoDisplay;

/// 按钮类型
#[derive(Component, Debug, Clone, Copy)]
pub enum ButtonType {
    StartGame,
    Continue,
    Options,
    Quit,
    Resume,
    MainMenu,
}
