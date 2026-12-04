# blenderesque_transform_gizmos
[![MIT/Apache 2.0](https://img.shields.io/badge/license-MIT%2FApache-blue.svg)](https://github.com/Dusty844/blenderesque_transform_gizmos#license)
[![crates.io](https://img.shields.io/crates/v/blenderesque_transform_gizmos)](https://crates.io/crates/blenderesque_transform_gizmos)
[![docs.rs](https://img.shields.io/docsrs/blenderesque_transform_gizmos)](https://docs.rs/blenderesque_transform_gizmos)

Modal transform gizmos for bevy, which are made to fairly match blender, including translation,
rotation & scale, including axis locking, snapping, numeric entry and undo or redo. Almost
everything is also behind a cargo feature.

https://github.com/user-attachments/assets/ab22b57e-f1bb-411a-99c8-b37a68112886

## Features

- Modal Transform, matches blender's keybinds by default: `G` for translation, `S` for scale,
  `R` for rotation. Press `R` again for trackball rotation. `X/Y/Z` to lock the axis (not on
  trackball), and `Shift+X/Y/Z` to lock the plane (again, not on trackball).
- Gizmo lines for each axis when locked to axis or plane, outlines and ui dot of the same color on
  the selected entity.
- Orientation Modes: Global, Local & View. You can switch between them either with the message
  system `OrientationIntent` or by repeatedly pressing one of the axis or plane locking keys
  during an operation, which alternates between global, local and no locked axis / plane.
- Grid snapping: holding `Ctrl` to step the movement, customizable per operation in the settings.
- Precision: holding `Shift` to slow down the effect of the mouse, also customizable per operation.
- Numeric entry: using the crate `mexe`, small formulas can be entered to get a precise value, valid
  characters include digits, brackets, multiply, divide, plus & minus. (`( ) * / + -`), can only
  be used when the axis is locked, or during a uniform scale (may change in the future).
- Undo / Redo: press `Ctrl+Z` to undo or `Ctrl+Shift+Z` to redo an action. If an entity is selected,
  this will undo/redo the last action done or undone by the entity. If no entity is selected, then
  the most recent done or undone action will be the target instead.
- Cargo features: A number of features to disable, if you wanted to insert your own implementation
  for example. This includes each operation, the numeric input, action history, gizmos,
  reflection, the axis and orientation system as well as the input (most importantly). If you
  aren't a fan of the way the input is handled in this crate, then you can disable the feature
  and use the crate messages to achieve what you want. note that numeric input depends on the
  axis feature.
- Currently uses Bevy 0.20.

## Usage

First, add `blenderesque_transform_gizmos` to the project alongside bevy:

```toml
# Cargo.toml
[dependencies]
bevy = "0.20"
blenderesque_transform_gizmos = "0.1"

```

Then, add the `BlenderTransformGizmoPlugin` to your app, and insert the `EditorCamera` tag component
onto your 3d camera, you can also optionally add the `BTGInfoWindowPlugin` to get the same ui as
the showcase video:

```rust,no_run

use bevy::prelude::*;
use blenderesque_transform_gizmos::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BlenderTransformGizmoPlugin, BTGInfoWindowPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
        EditorCamera,               // required
    ));

    commands.spawn((
        PointLight { shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(68, 92, 255))),
    ));
}

```

Things to note: the gizmo plugin adds a 2d camera for the ui dot, with render layers on 1 and order
on 100, but only spawns with the gizmo feature.

## Keybindings

When using the default input feature, the resource `BlenderTransformKeybinds` will dictate the
controls used, and has the following defaults:

| action | default |
|---|---|
| translate / rotate / scale | `G` / `R` / `S` |
| lock axis | `X` / `Y` / `Z` |
| lock plane | `Shift` + axis |
| trackball rotate | `R` while rotating |
| toggle Global / Local | axis / plane twice |
| grid snap | `Ctrl` (hold) |
| precision | `Shift` (hold) |
| numeric entry | `( ) * / + -` or digit while axis is locked |
| cancel / confirm | `Esc` / `Enter` or release  left click |
| undo / redo | `Ctrl+Z` / `Ctrl+Shift+Z` |

## Feature Table

| feature | default | adds |
|---|---|---|
| translation | yes | `G`, translation, including snap and precision |
| rotation | yes | `R` rotation, including snap and precision |
| trackball | yes | `R` twice, two axis free rotation |
| scale | yes | `S` uniform / plane / axis scaling, includes snap and alternate behaviour during precision |
| axis | yes | `AxisState`, `AxisIntent`, `X/Y/Z` axis and plane locking, axis gizmo (gizmo requires feature) |
| orientation | yes | `OrientationState`, `OrientationIntent`, orientation switching. |
| input | yes | key presses resulting in actions, keybind resource, click selection, bevy mesh picking feature |
| action_history | yes | undo/redo |
| numeric_input | yes | typed values, requires `axis` feature, pulls crate `mexe` |
| gizmos | yes | outline, selection dot, axis lines (with `axis` feature), pulls in `bevy_mod_outline` |
| reflect | no | Reflect on settings, keybinds, history |

no features will only pull in a barebones state machine, which should be driven with the
`TransformIntent` messages, `TransformOperation` system set, the `SelectedEntity` Resource,
which has Entity::PLACEHOLDER as none and also controls snapping and precision (use this to select
entities without the input feature), and a barebones settings, each feature adds something to this.

if you wish to implement your own input (which is recommended if you are unhappy with the default
input), then see the `input` module for more information.

## Version Table

| `bevy` | `blenderesque_transform_gizmos` |
|---|---|
| 0.20 | 0.1 |

## License

This project is dual-licensed under either

- MIT License: Available [online](http://opensource.org/licenses/MIT)
- Apache License, Version 2.0: Available [online](http://www.apache.org/licenses/LICENSE-2.0)

at your option.
