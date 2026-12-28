use bevy::prelude::*;

// debug用
use bevy::remote::{http::RemoteHttpPlugin, RemotePlugin}; // Bevy Inspector

use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

// fn main
fn main() {
    let mut app = App::new();

    // debug
    app
    .add_plugins(RemotePlugin::default()) // for Bevy Inspector
    .add_plugins(RemoteHttpPlugin::default()) // for Bevy Inspector
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    app
    .add_plugins(DefaultPlugins)
    .add_systems(Startup, setup)
    .run();
}

// セットアップ関数.
fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // カメラの追加 (描画に必要).
    commands.spawn(Camera2d);

    // 画像の読み込み.
    let image = asset_server.load("images/papa.png");

    // 画像を表示するスプライトを作成.
    commands.spawn((
        Sprite::from_image(image),
        Transform::from_xyz(0.0, 0.0, 0.0), // 位置
    ));
}