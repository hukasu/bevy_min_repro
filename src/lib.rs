use bevy::{input::common_conditions::input_just_pressed, prelude::*, window::WindowMode};

#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                rotate,
                switch_window_mode.run_if(input_just_pressed(KeyCode::Space)),
            ),
        )
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(3., 2., 3.)).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_translation(Vec3::new(0., 5., 5.)).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(asset_server.add(Cuboid::new(1., 1., 1.).mesh().build())),
        MeshMaterial3d(asset_server.add(StandardMaterial {
            base_color_texture: Some(asset_server.load("bevy_bird_dark.png")),
            ..Default::default()
        })),
    ));
}

fn rotate(meshes: Query<&mut Transform, With<Mesh3d>>, time: Res<Time>) {
    let elapsed = time.elapsed_secs();
    for mut transform in meshes {
        transform.rotation = Quat::from_axis_angle(Vec3::Y, elapsed);
    }
}

fn switch_window_mode(mut window: Single<&mut Window>) {
    if matches!(window.mode, WindowMode::Windowed) {
        window.mode =
            WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current);
    } else {
        window.mode = WindowMode::Windowed;
    }
}
