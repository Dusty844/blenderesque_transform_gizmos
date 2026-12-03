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

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
pub struct BlenderTransformKeybinds{
    pub translation_key: KeyCode,
    pub rotation_key: KeyCode,
    pub scale_key: KeyCode,
    #[cfg(feature = "axis")]
    pub x_axis_key: KeyCode,
    #[cfg(feature = "axis")]
    pub y_axis_key: KeyCode,
    #[cfg(feature = "axis")]
    pub z_axis_key: KeyCode,
    #[cfg(feature = "axis")]
    pub invert_key: KeyCode,
    pub grid_snap: KeyCode,
    pub precision: KeyCode,
    pub exit_key: KeyCode,
    pub confirm_key: KeyCode,
    #[cfg(feature = "action_history")]
    pub undo_redo: KeyCode,
    #[cfg(feature = "action_history")]
    pub redo_modifier: KeyCode,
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
