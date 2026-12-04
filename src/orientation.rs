use bevy::prelude::*;

use crate::{TransformState, BlenderTransformSettings, helper::reset_transform, read_transform_intent};

/// The current orientation state, which is the same in blender, this mainly has an effect on the
/// axis state if that is included, but it also has an effect on the grid snap. If Orientation is disabled, the transformations operate as if under the `Local` mode
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum OrientationState{
    #[default]
    /// The object's own axes, makes the translations relative to it's own global rotation.
    Local,
    /// The world axes, makes the translations relative to the global axes, can cause shear while
    /// scaling an object non-uniformly
    Global,
    /// The axes of the camera are used, so X points to the right of the viewport, Y points up the
    /// viewport and Z points into the screen.
    View,
    /// The axes of the object of the parent, this behaves the same as local if there is no a
    /// parent, or it's transform is IDENTITY.
    Parent,
}

/// The Intent for OrientationState, `switch` is the state that you you wish to put the object into.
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
            state_changed::<TransformState>));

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

#[cfg(any(
    feature = "translation",
    feature = "scale",
    all(feature = "axis", feature = "rotation"),
    all(feature = "axis", feature = "gizmos")
))]
pub(crate) fn orientation_basis(
    orientation: OrientationState,
    local: Quat,
    parent: Quat,
    cam: Quat,
) -> Quat {
    match orientation {
        OrientationState::Global => Quat::IDENTITY,
        OrientationState::Local => local,
        OrientationState::Parent => parent,
        OrientationState::View => cam,
    }
}

