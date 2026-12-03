use bevy::{
     dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin, InfiniteGridSettings}, prelude::*, window::{CursorGrabMode, CursorOptions}
};

use blenderesque_transform_gizmos::*;


fn main() {
    App::new()
        .add_plugins((DefaultPlugins,
            BlenderTransformGizmoPlugin,
            InfiniteGridPlugin,
            BTGInfoWindowPlugin, //spawns the text node and keeps it updated, optional
        ))
        .add_systems(Startup, (scene.spawn(), toggle_cursor))
        .run();
}

/// set up a simple 3D scene
fn scene() -> impl SceneList {
    bsn_list! {
        #CircularBase
        Mesh3d(asset_value(Circle::new(4.0)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
        --
        #Cube
        Mesh3d(asset_value(Cuboid::new(1.0, 1.0, 1.0)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::srgb_u8(68, 92, 255)))
        Transform::from_xyz(0.0, 0.5, 0.0)
        --
        #Cylinder
        Mesh3d(asset_value(Cylinder::new(0.5, 1.0)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::srgb_u8(124, 144, 255)))
        Transform::from_xyz(1.0, 0.5, 3.0)
        Children [
            #Cube2
            Mesh3d(asset_value(Cuboid::new(1.0, 1.0, 1.0)))
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::srgb_u8(124, 112, 155)))
            Transform::from_xyz(1.0, 2.5, 1.0)
        ]
        --
        PointLight {
            shadow_maps_enabled: true,
        }
        Transform::from_xyz(4.0, 8.0, 4.0)
        --
        Camera3d
        Transform::from_xyz(-4.5, 7.0, 16.0).looking_at(Vec3::ZERO, Vec3::Y)
        EditorCamera
        --
        InfiniteGrid
        InfiniteGridSettings::default()
    }
}


fn toggle_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.grab_mode = CursorGrabMode::Confined;
}
