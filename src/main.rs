use bevy::prelude::*;

fn main() {
    App::new()
        // 添加默认插件（维持我们之前看到的那个游戏窗口）
        .add_plugins(DefaultPlugins) 
        // 告诉 Bevy：在游戏刚启动时，运行一次 `hello_world` 系统
        .add_systems(Startup, hello_world) 
        .run();
}

// 这是一个普通的 Rust 函数，但在 Bevy 中，它被称为一个 System（系统）
fn hello_world() {
    println!("Hello, World! 欢迎来到 Bevy 的 ECS 世界！");
}