use bevy::prelude::*;

// debug用
use bevy::remote::{http::RemoteHttpPlugin, RemotePlugin}; // Bevy Inspector (VS Code 拡張機能) 用

use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

fn main() {
    let mut app = App::new();

    // 1. まず DefaultPlugins を追加。
    //    Assets<Shader>, Assets<Image>, AssetServer などはここで登録される。
    //    これを先にしないと EguiPlugin の初期化で "Assets<Shader> does not exist" とパニックする。
    #[cfg(not(feature = "debug"))]
    app.add_plugins(DefaultPlugins);

    // 2. デバッグ用プラグインは DefaultPlugins の「後」に追加する。
    #[cfg(feature = "debug")]
    app
    .add_plugins(DefaultPlugins)
    .add_plugins(RemotePlugin::default())          // Bevy Inspector (VS Code 拡張機能) 用サーバー
    .add_plugins(RemoteHttpPlugin::default())
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    app.add_systems(Startup, setup)
        .run();
}

// セットアップ関数.
fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // カメラの追加 (描画に必要).
    commands.spawn(Camera2d);

    // 画像の読み込み. assets/images/papa.png が存在している必要があります.
    let image = asset_server.load("images/papa.png");

    // 画像を表示するスプライトを作成.
    commands.spawn((
        Sprite::from_image(image),
        Transform::from_xyz(0.0, 0.0, 0.0), // 位置
    ));
}
