use bevy::prelude::*;

use crate::{BlenderTransformSettings, axis::AxisState, helper::reset_transform};


// orientation file & plugin

pub struct BTGOrientationPlugin;

impl Plugin for BTGOrientationPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<OrientationState>();

        app.add_systems(OnExit(OrientationState::Global), reset_transform);
        app.add_systems(OnExit(OrientationState::Local), reset_transform);
        app.add_systems(OnExit(OrientationState::View), reset_transform);

    }
}


#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States, Reflect)]
pub enum OrientationState{
    #[default]
    Global,
    Local,
    View,
}


pub(crate) fn orientation_rotation(
    orientation: &OrientationState,
    parent_gt: &GlobalTransform,
    camera_gt: &GlobalTransform,
) -> Quat {
    match orientation {
        OrientationState::Local => parent_gt.rotation(),
        OrientationState::Global => Quat::IDENTITY,
        OrientationState::View => camera_gt.rotation(),
    }
}

pub(crate) fn cycle_axis_states(
    first_state: AxisState,
    axis_state: &Res<State<AxisState>>,
    mut next_axis_state: Mut<NextState<AxisState>>,
    orientation_state: &Res<State<OrientationState>>,
    mut next_orientation_state: Mut<NextState<OrientationState>>,
    settings: &Res<BlenderTransformSettings>,
    
){
    if *axis_state.get() == first_state {
        if *orientation_state.get() == settings.default_orientation {
            if settings.default_orientation == OrientationState::Global {
                next_orientation_state.set(OrientationState::Local);
            } else {
                next_orientation_state.set(OrientationState::Global);
            }
        } else {
            next_axis_state.set(AxisState::Camera);
            next_orientation_state.set(settings.default_orientation);
        }

        
    } else {
        next_axis_state.set(first_state);
        next_orientation_state.set(settings.default_orientation);
    }
}
