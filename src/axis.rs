use bevy::prelude::*;

use crate::{TransformState, helper::reset_transform, read_transform_intent};

/// The current axis state, works the same way as the main state.
/// The Camera branch is also equivalent to "no axis".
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


/// The Intent for the AxisState, feed in the AxisState branch that you desire to switch to.
#[derive(Clone, Copy, Message)]
pub struct AxisIntent{
    pub switch: AxisState,
}

impl AxisIntent {
    pub fn new(switch: AxisState) -> Self {
        Self {
            switch
        }
    }
} 

pub(crate) struct BTGAxisPlugin;

impl Plugin for BTGAxisPlugin{
    fn build(&self, app: &mut bevy::app::App) {

        app.init_state::<AxisState>();

        app.add_systems(Update, reset_axis.run_if(
            state_changed::<TransformState>));

        app.add_message::<AxisIntent>();

        app.add_systems(OnExit(AxisState::Camera), reset_transform);
        app.add_systems(OnExit(AxisState::X), reset_transform);
        app.add_systems(OnExit(AxisState::Y), reset_transform);
        app.add_systems(OnExit(AxisState::Z), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneYZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXY), reset_transform);


        app.add_systems(PostUpdate, read_axis_intent.before(read_transform_intent));
        
    }
}


fn read_axis_intent(
    mut intent_r: MessageReader<AxisIntent>,
    mut next_axis: ResMut<NextState<AxisState>>,
){
    for intent in intent_r.read() {
        next_axis.set(intent.switch);
    }
}



fn reset_axis(mut intent_w: MessageWriter<AxisIntent>,
) {
    intent_w.write(AxisIntent::new(AxisState::Camera));
}


