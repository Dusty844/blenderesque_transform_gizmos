use bevy::prelude::*;

use crate::{BlenderTransformGizmoState, BlenderTransformKeybinds, BlenderTransformSettings, helper::reset_transform, orientation::{OrientationState, cycle_axis_states}};

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum AxisState{
    #[default]
    Camera,
    X,
    Y,
    Z,
    PlaneYZ,
    PlaneXZ,
    PlaneXY,
}

pub(crate) struct BTGAxisPlugin;

impl Plugin for BTGAxisPlugin{
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update,
            switch_axis_state.run_if(
                in_state(BlenderTransformGizmoState::None).nor_eager(in_state(BlenderTransformGizmoState::Trackball))
        ));

        app.init_state::<AxisState>();

        app.add_systems(Update, reset_axis.run_if(
            state_changed::<BlenderTransformGizmoState>));


        app.add_systems(OnExit(AxisState::Camera), reset_transform);
        app.add_systems(OnExit(AxisState::X), reset_transform);
        app.add_systems(OnExit(AxisState::Y), reset_transform);
        app.add_systems(OnExit(AxisState::Z), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneYZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXY), reset_transform);
        
    }
}


fn switch_axis_state(
    axis_state: Res<State<AxisState>>,
    orientation_state: Res<State<OrientationState>>,
    mut next_axis_state: ResMut<NextState<AxisState>>,
    mut next_orientation_state: ResMut<NextState<OrientationState>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    keybinds: Res<BlenderTransformKeybinds>,
    settings: Res<BlenderTransformSettings>,
){
    //slightly less verbose, i might even want to move the keyboard stuff there too.
    if keyboard_input.just_pressed(keybinds.x_axis_key){
        if keyboard_input.pressed(keybinds.invert_key){
            cycle_axis_states(
                AxisState::PlaneYZ,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        } else {
            cycle_axis_states(
                AxisState::X,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        }
    }
    if keyboard_input.just_pressed(keybinds.y_axis_key){
        if keyboard_input.pressed(keybinds.invert_key){
            cycle_axis_states(
                AxisState::PlaneXZ,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        } else {
            cycle_axis_states(
                AxisState::Y,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        }
    }
    if keyboard_input.just_pressed(keybinds.z_axis_key){
        if keyboard_input.pressed(keybinds.invert_key){
            cycle_axis_states(
                AxisState::PlaneXY,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        } else {
            cycle_axis_states(
                AxisState::Z,
                &axis_state,
                next_axis_state.reborrow(),
                &orientation_state,
                next_orientation_state.reborrow(),
                &settings
            );
        }
    }
}

fn reset_axis(mut next_axis_state: ResMut<NextState<AxisState>>) {
    next_axis_state.set(AxisState::Camera);
}
