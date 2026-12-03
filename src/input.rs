//! The default input layer.
//!
//! This module handles all device input, including mouse clicks, key presses and text.
//!
//! It makes changes to the state of the plugin by writing messages with [`TransformIntent`],
//! and when enabled, [`AxisIntent`], [`OrientationIntent`] and [`ReversionIntent`]. The `snap` and
//! `precision` bools on [`SelectedEntity`] are also modified to enable or disable grid snap and
//! precision modes on the operation.
//!
//! The default input however, uses bevy's default keyboard and mouse input, with one keyboard
//! input for each action, along with some hard coded mouse input. And so is very rigid, even with the
// keybinds resource.
//!
//! if you find the default input does not suit your needs, then i would recommend disabling the
//! `input` feature and reimplementing it yourself, using the struct and message writers described
//! above.
//!
//! | Struct / Message | application by you | application by the crate |
//! |---|---|---|
//! | [`TransformIntent::Start(state)`] | use to set a new state from idle or to change states, but not to cancel altogether | captures the entity's transform and current cursor postion and saves it, resets accum_delta to `Vec2::ONE` for scale and `Vec2::ZERO` otherwise |
//! | [`TransformIntent::Confirm`] | used to confirm and save an operation  | captures the entity's transform and uses it to create an action to be used by the history plugin/feature. copies said result to `start_transform`, which it then promptly gets reset to.  |
//! | [`TransformIntent::Exit`] | used to cancel an operation  | resets the entities transform (as done in confirm) but without saving anything. [`TransformIntent::Start(state)`] can be used instead, but this is more correct. |
//! | [`AxisIntent`] | used to change the current axis state, including none, `X/Y/Z` and the respective plane versions | sets the [`AxisState`], which is then used by the operations other than trackball. |
//! | [`OrientationIntent`] | used to change the orientation state, includes `Local` `Global` & `View` | sets the [`OrientationState`], which is then used in the operations (other than trackball). |
//! | [`ReversionIntent`] | used to trigger an undo or redo, depending on the enum branch (self explanatory) | Triggers an undo or redo, if an entity is selected via [`SelectedEntity`], then the local history of that specific entity will be undone/redone. If an entity is not selected (`entity == Entity::PLACEHOLDER`), then the most recent action/least recent undo will be undone/redone. |
//! | [`SelectedEntity`] | used to set the current entity, as well as set the current status of grid snap and precision modes | Handles the current Action before being commited. also is the source of truth internally to whether grid snap or precision are enabled. |
//! | [`OperationTransformOps`] | put input before this system set in update (any ui updates after) | The system set where the operations take place, i.e translation, rotation, scale and trackball rotation. |
//!
//! Intents may be written any time before PostUpdate, particularly `read_transform_intent`.
//!
//! Anything that writes snap or precision ([`SelectedEntity`]) needs to be before the
//! [`OperationTransformOps`] system set. so that there is no frame gap between input and action.
//!
//! # Simple Example
//!
//! ```rust,no_run
//! use bevy::prelude::*;
//! use blenderesque_transform_gizmos::*;
//!
//! fn my_transform_keys(
//!     keys: Res<ButtonInput<KeyCode>>,
//!     state: Res<State<BlenderTransformGizmoState>>,
//!     mut intent: MessageWriter<TransformIntent>,
//! ) {
//!     use BlenderTransformGizmoState as S;
//!
//!     if keys.just_pressed(KeyCode::KeyW) && *state.get() != S::Translate {
//!         intent.write(TransformIntent::Start(S::Translate));
//!     }
//!     if keys.just_pressed(KeyCode::KeyE) && *state.get() != S::Trackball {
//!
//!         // pressing rotate twice initiates a trackball rotation operation
//!         if *state.get() == S::Rotate {
//!             intent.write(TransformIntent::Start(S::Trackball));
//!         } else {
//!             intent.write(TransformIntent::Start(S::Rotate));
//!         }
//!     }
//!     if keys.just_pressed(KeyCode::KeyS) && *state.get() != S::Scale {
//!         intent.write(TransformIntent::Start(S::Scale));
//!     }
//!     if keys.just_pressed(KeyCode::Escape) {
//!         intent.write(TransformIntent::Exit);
//!     }
//!     if keys.just_pressed(KeyCode::Enter) && *state.get() != S::None {
//!         intent.write(TransformIntent::Confirm);
//!     }
//!
//! }
//!
//! ```
//!
//! Selection also needs to be replaced if input is disabled, which just looks like using
//! mesh picking or something else to set the Entity field in [`SelectedEntity`]. set to
//! `Entity::PLACEHOLDER` if you want no entity selected.
//!
//! Clearing selection during an operation is untested behaviour and probably breaks things. if you
//! need to unselect, check if an operation is current using the [`BlenderTransformGizmoState`], and
//! cancel or confirm the current operation using the intent.
//!
//! Safeguards to stop this behaviour may be implemented later down the line.
//!
//! `ClickList` & `BlenderTransformKeybinds` are the property of this feature / module, if you want
//! your own input, you'll obviously have to make your own versions of these.


use bevy::prelude::*;
#[cfg(feature = "action_history")]
use crate::action_history::ReversionIntent;
#[cfg(feature = "axis")]
use crate::axis::{AxisIntent, AxisState};
#[cfg(all(feature = "axis", feature = "orientation"))]
use crate::orientation::{OrientationIntent, OrientationState};
#[cfg(feature = "gizmos")]
use crate::{gizmos::Dot};

#[cfg(feature = "gizmos")]
use bevy_mod_outline::OutlineVolume;



#[cfg(any(feature = "gizmos",
    all(feature = "axis", feature = "orientation")
))]
use crate::BlenderTransformSettings;
use crate::{OperationTransformOps, TransformIntent};
use crate::{BlenderTransformGizmoState, SelectedEntity};

#[derive(Resource, Clone, Reflect, Default)]
pub(crate) struct ClickList(
    Vec<Entity>,
);


fn selectable(
    click: On<PointerRelease>,
    mut clicklist: ResMut<ClickList>,
    main_state: Res<State<BlenderTransformGizmoState>>,
)
{
    if click.button == PointerButton::Primary
        && *main_state.get() == BlenderTransformGizmoState::None
    {
        clicklist.0.push(click.entity);
    }  
}

pub(crate) struct BTGInputPlugin;

impl Plugin for BTGInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeshPickingPlugin);

        app.insert_resource(ClickList::default());
        app.add_observer(selectable);
        app.insert_resource(BlenderTransformKeybinds::default());

        app.add_systems(Last, handle_clicklist.run_if(
            in_state(BlenderTransformGizmoState::None)).before(switch_main_state)
        );

        app.add_systems(Update, switch_main_state.before(OperationTransformOps));

        #[cfg(feature = "axis")]
        app.add_systems(Update,
            switch_axis_state.run_if(
                in_state(BlenderTransformGizmoState::None)
                    .nor_eager(in_state(BlenderTransformGizmoState::Trackball))
        ));

        
    }
}

/// The keybinds resource that holds all the 
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
pub struct BlenderTransformKeybinds{
    /// Key to initiate translation
    pub translation_key: KeyCode,
    /// Key to initiate rotation and trackball rotation
    pub rotation_key: KeyCode,
    /// Key to initiate scale
    pub scale_key: KeyCode,
    /// Key to enter lock to or about the X axis
    #[cfg(feature = "axis")]
    pub x_axis_key: KeyCode,
    /// Key to enter lock to or about the Y axis
    #[cfg(feature = "axis")]
    pub y_axis_key: KeyCode,
    /// Key to enter lock to or about the Z axis
    #[cfg(feature = "axis")]
    pub z_axis_key: KeyCode,
    /// Key to enable invert mode, causing any of the axis keys to instead enter into the respective
    /// plane mode
    #[cfg(feature = "axis")]
    pub invert_key: KeyCode,
    /// Key to enable the grid snap, release of the key disables grid snap
    pub grid_snap: KeyCode,
    /// Key to enable the precision, release of the key disables precision
    pub precision: KeyCode,
    /// Key to exit the current operation
    pub exit_key: KeyCode,
    /// Key to confirm the current operation
    pub confirm_key: KeyCode,
    /// Key to trigger undo
    #[cfg(feature = "action_history")]
    pub undo_redo: KeyCode,
    /// Key to trigger redo instead of undo, when held alongside `undo_redo`
    #[cfg(feature = "action_history")]
    pub redo_modifier: KeyCode,
    /// Additional modifier used for undo redo, so that the keys can be `Ctrl+Z` & `Ctrl+Shift+Z`,
    /// this is an example of why you may want to make your own input.
    #[cfg(feature = "action_history")]
    pub modifier: KeyCode,
}

impl Default for BlenderTransformKeybinds{
    fn default() -> Self {
        Self{
            translation_key: KeyCode::KeyG,
            rotation_key: KeyCode::KeyR,
            scale_key: KeyCode::KeyS,
            #[cfg(feature = "axis")]
            x_axis_key: KeyCode::KeyX,
            #[cfg(feature = "axis")]
            y_axis_key: KeyCode::KeyY,
            #[cfg(feature = "axis")]
            z_axis_key: KeyCode::KeyZ,
            #[cfg(feature = "axis")]
            invert_key: KeyCode::ShiftLeft,
            grid_snap: KeyCode::ControlLeft,
            precision: KeyCode::ShiftLeft,
            exit_key: KeyCode::Escape,
            confirm_key: KeyCode::Enter,
            #[cfg(feature = "action_history")]
            modifier: KeyCode::ControlLeft,
            #[cfg(feature = "action_history")]
            undo_redo: KeyCode::KeyZ,
            #[cfg(feature = "action_history")]
            redo_modifier: KeyCode::ShiftLeft,
        }
    }
}

// was having trouble with entity selection because the window would be
// selected last, i think you can turn that off but then this would have
// to change again, and i don't really know how that would work.
fn handle_clicklist(
    mut clicklist: ResMut<ClickList>,
    mut selected_entity: ResMut<SelectedEntity>,
    mut next_transform_state: ResMut<NextState<BlenderTransformGizmoState>>,
    #[cfg(feature = "gizmos")]
    mut commands: Commands,
    #[cfg(feature = "gizmos")]
    mut dot: Single<&mut Visibility, With<Dot>>,
    t_q: Query<&GlobalTransform>,
    window_q: Single<Entity, With<Window>>,
    #[cfg(feature = "gizmos")]
    settings: Res<BlenderTransformSettings>,
) {
    let mut current = Entity::PLACEHOLDER;
    let mut transform = Transform::default();
    if clicklist.0.len() != 0 {
        for clicked_entity in &clicklist.0 {
            if let Ok(t) = t_q.get(*clicked_entity) {
                transform = t.compute_transform();
                current = *clicked_entity;
                break; 
            }
            if window_q.index() == clicked_entity.index() {
                if current == Entity::PLACEHOLDER {
                    current = Entity::PLACEHOLDER;
                } else {
                    continue;
                } 
            }
        }
        #[cfg(feature = "gizmos")]
        if selected_entity.entity != Entity::PLACEHOLDER {
            commands.entity(selected_entity.entity).try_remove::<OutlineVolume>();
        }
        selected_entity.entity = current;
        #[cfg(feature = "gizmos")]
        if current == Entity::PLACEHOLDER {
            **dot = Visibility::Hidden;
        } else {
            **dot = Visibility::Inherited;
        }
        #[cfg(feature = "gizmos")]
        commands.entity(selected_entity.entity).try_insert(OutlineVolume{
            visible: true,
            width: 2.0,
            colour: settings.selected_color,
        });
        selected_entity.start_transform = transform;
        next_transform_state.set(BlenderTransformGizmoState::None);
        clicklist.0.clear();
        

        
    }
    
}

fn switch_main_state(
    main_state: Res<State<BlenderTransformGizmoState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    keybinds: Res<BlenderTransformKeybinds>,
    mut clicklist: ResMut<ClickList>,
    mut intent: MessageWriter<TransformIntent>,
    #[cfg(feature = "action_history")]
    mut action_m: MessageWriter<ReversionIntent>,
    mut selected: ResMut<SelectedEntity>,
){
    type MainState = BlenderTransformGizmoState;
    if keys.just_pressed(keybinds.translation_key)  && *main_state.get() != MainState::Translate {
        intent.write(TransformIntent::Start(MainState::Translate));

    }
    if keys.just_pressed(keybinds.rotation_key) && *main_state.get() != MainState::Trackball {
        if *main_state.get() == BlenderTransformGizmoState::Rotate {
            intent.write(TransformIntent::Start(MainState::Trackball));

        } else {
            intent.write(TransformIntent::Start(MainState::Rotate));

        }
    }
    if keys.just_pressed(keybinds.scale_key) && *main_state.get() != MainState::Scale {
        intent.write(TransformIntent::Start(MainState::Scale));
    }
    if keys.just_pressed(keybinds.exit_key) {
        intent.write(TransformIntent::Exit);

    }
    if (keys.just_pressed(keybinds.confirm_key)  ||
        mouse_button_input.just_released(MouseButton::Left))
        && *main_state.get() != MainState::None {
        intent.write(TransformIntent::Confirm);
        clicklist.0.clear();

    }
    selected.snap = keys.pressed(keybinds.grid_snap);
    

    selected.precision = keys.pressed(keybinds.precision);
    
       

    #[cfg(feature = "action_history")]
    {
        let target = if selected.entity != Entity::PLACEHOLDER {
            Some(selected.entity)
        } else {
            None
        };

        if keys.pressed(keybinds.modifier) && keys.just_pressed(keybinds.undo_redo) {
            action_m.write(ReversionIntent {
                redo: keys.pressed(keybinds.redo_modifier),
                entity: target
            });
        }
    }
    
    
}

#[cfg(feature = "axis")]
fn switch_axis_state(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    keybinds: Res<BlenderTransformKeybinds>,
    #[cfg(feature = "orientation")]
    settings: Res<BlenderTransformSettings>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,    
    #[cfg(feature = "orientation")]
    orientation_intent_w: MessageWriter<OrientationIntent>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(feature = "axis")]
    axis_intent_w: MessageWriter<AxisIntent>,

){
    //slightly less verbose, i might even want to move the keyboard stuff there too.
    let (axis, plane) = if keyboard_input.just_pressed(keybinds.x_axis_key) {
        (AxisState::X, AxisState::PlaneYZ)
    } else if keyboard_input.just_pressed(keybinds.y_axis_key) {
        (AxisState::Y, AxisState::PlaneXZ)
    } else if keyboard_input.just_pressed(keybinds.z_axis_key) {
        (AxisState::Z, AxisState::PlaneXY)
    } else {
        return;
    };
    let target = if keyboard_input.pressed(keybinds.invert_key) { plane } else { axis };

    cycle_axis_states(
        target,
        #[cfg(feature = "orientation")]
        settings,
        #[cfg(feature = "orientation")]
        orientation_state,
        #[cfg(feature = "orientation")]
        orientation_intent_w,
        axis_state,
        axis_intent_w
    );
}

#[cfg(feature = "axis")]
pub(crate) fn cycle_axis_states(
    first_state: AxisState,
    #[cfg(feature = "orientation")]
    settings: Res<BlenderTransformSettings>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,    
    #[cfg(feature = "orientation")]
    mut orientation_intent_w: MessageWriter<OrientationIntent>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(feature = "axis")]
    mut axis_intent_w: MessageWriter<AxisIntent>,
    
){
    if *axis_state.get() == first_state {
    #[cfg(feature = "orientation")]
    {
        if *orientation_state.get() == settings.default_orientation {
            if settings.default_orientation == OrientationState::Global {
            orientation_intent_w.write(OrientationIntent::new(OrientationState::Local));
            } else {
            orientation_intent_w.write(OrientationIntent::new(OrientationState::Global));
            }
        } else {
            axis_intent_w.write(AxisIntent::new(AxisState::Camera));
            orientation_intent_w.write(OrientationIntent::new(settings.default_orientation));
        }
    }
    #[cfg(not(feature = "orientation"))]
    axis_intent_w.write(AxisIntent::new(AxisState::Camera));
    } else {
        axis_intent_w.write(AxisIntent::new(first_state));
        #[cfg(feature = "orientation")]
        orientation_intent_w.write(OrientationIntent::new(settings.default_orientation));
    }
}
