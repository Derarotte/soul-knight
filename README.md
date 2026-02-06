# Soul Knight (元气骑士)

一款使用 Bevy 游戏引擎构建的 Roguelike 俯视角射击游戏。

## 项目结构

```
src/
├── main.rs          # 程序入口
├── states.rs        # 游戏状态机
├── components.rs    # 通用组件
├── resources.rs     # 全局资源
├── utils.rs         # 工具函数
├── game/            # 游戏核心
│   ├── mod.rs
│   └── setup.rs
├── player/          # 玩家系统
│   ├── mod.rs
│   ├── components.rs
│   └── systems.rs
├── enemy/           # 敌人系统
│   ├── mod.rs
│   ├── components.rs
│   ├── systems.rs
│   ├── spawner.rs
│   └── ai.rs
├── weapon/          # 武器系统
│   ├── mod.rs
│   ├── components.rs
│   ├── systems.rs
│   └── bullet.rs
├── dungeon/         # 地牢生成
│   ├── mod.rs
│   ├── generator.rs
│   ├── room.rs
│   └── tile.rs
├── ui/              # UI系统
│   ├── mod.rs
│   ├── components.rs
│   ├── hud.rs
│   └── menu.rs
└── systems/         # 公共系统
    ├── mod.rs
    ├── camera.rs
    ├── collision.rs
    └── damage.rs
```

## 技术栈

- **Bevy 0.15** - 游戏引擎
- **bevy_rapier2d** - 2D物理引擎
- **rand** - 随机数生成
- **serde** - 序列化支持

## 开发

```bash
# 开发模式运行（使用动态链接加快编译）
cargo run --features dev

# Release 模式运行
cargo run --release

# 构建
cargo build --release
```

## 游戏特性

- ✅ 状态机管理（主菜单、游戏中、暂停等）
- ✅ 玩家控制（WASD移动，鼠标瞄准）
- ✅ 敌人AI系统
- ✅ 武器和子弹系统
- ✅ 程序化地牢生成
- ✅ 物理碰撞
- ✅ HUD界面
- 🚧 多种角色
- 🚧 多种武器
- 🚧 Boss战
- 🚧 道具和掉落
- 🚧 存档系统

## 控制

- **WASD / 方向键** - 移动
- **鼠标** - 瞄准
- **鼠标左键** - 射击
- **空格** - 技能
- **E** - 交互
- **Shift** - 闪避
- **ESC** - 暂停

## License

MIT
