use bevy::prelude::*;

use crate::{BlenderTransformGizmoState, BlenderTransformSettings, helper::reset_transform, read_transform_intent};

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum OrientationState{
    #[default]
    Global,
    Local,
    View,
}

#[derive(Clone, Copy, Message)]
pub struct OrientationIntent{
    pub switch: OrientationState,
}

#[cfg(all(feature = "axis", feature = "input"))]
impl OrientationIntent {
    pub fn new(switch: OrientationState) -> Self {
        Self {
            switch
        }
    }
} 


// orientation file & plugin

pub struct BTGOrientationPlugin;

impl Plugin for BTGOrientationPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        
        app.init_state::<OrientationState>();
        app.add_message::<OrientationIntent>();


        app.add_systems(OnExit(OrientationState::Global), reset_transform);
        app.add_systems(OnExit(OrientationState::Local), reset_transform);
        app.add_systems(OnExit(OrientationState::View), reset_transform);

        app.add_systems(Update, reset_orientation.run_if(
            state_changed::<BlenderTransformGizmoState>));

        app.add_systems(PostUpdate, read_orientation_intent.before(read_transform_intent));


    }
}

fn read_orientation_intent(
    mut intent_r: MessageReader<OrientationIntent>,
    mut next_axis: ResMut<NextState<OrientationState>>,
){
    for intent in intent_r.read() {
        next_axis.set(intent.switch);
    }
}


fn reset_orientation(
    settings: Res<BlenderTransformSettings>,
    mut next_orientation_state: ResMut<NextState<OrientationState>>,
) {
    next_orientation_state.set(settings.default_orientation);
}

#[cfg(feature = "scale")]
pub(crate) fn scale_p_r(orientation_state: OrientationState, current: Quat, cam: Quat) -> Quat {
    match orientation_state {
        OrientationState::Local => current,
        OrientationState::Global => Quat::IDENTITY,
        OrientationState::View => cam,
    }
}

#[cfg(any(
    all(feature = "orientation", feature = "translation"),
    all(feature = "axis", feature = "rotation")
))]
pub(crate) fn parent_p_r(
    orientation: &OrientationState,
    parent: Quat,
    cam: Quat,
) -> Quat {
    match orientation {
        OrientationState::Local => parent,
        OrientationState::Global => Quat::IDENTITY,
        OrientationState::View => cam,
    }
}

