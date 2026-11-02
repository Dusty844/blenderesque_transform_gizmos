use bevy::prelude::*;
use bevy_mod_outline::{OutlinePlugin, OutlineVolume};

use crate::{action_history::{Action, BTGActionHistoryPlugin}, gizmos::{AxesGizmos, draw_gizmo_axes, set_gizmo_settings}, helper::{cycle_axis_states, reset_transform}, rotate::BTGRotationPlugin, scale::BTGScalePlugin, trackball::BTGTrackballPlugin, translate::BTGTranslationPlugin};

mod translate;
mod trackball;
mod rotate;
pub(crate) mod helper;
pub mod gizmos;
mod scale;

mod action_history;

pub struct BlenderTransformGizmoPlugin;

impl Plugin for BlenderTransformGizmoPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MeshPickingPlugin, OutlinePlugin::JUMP_FLOOD));

        app.add_plugins((
            BTGTranslationPlugin,
            BTGRotationPlugin,
            BTGScalePlugin,
            BTGTrackballPlugin,
            BTGActionHistoryPlugin
        ));

        
        
        app.insert_resource(ClickList::default());
        app.insert_resource(SelectedEntity::default());
        app.insert_resource(BlenderTransformSettings::default());
        app.insert_resource(BlenderTransformKeybinds::default());

        app.init_state::<BlenderTransformGizmoState>();
        app.init_state::<AxisState>();
        app.init_state::<OrientationState>();
        
        app.add_systems(Update, switch_main_state);

        app.add_systems(Update,
            switch_axis_state.run_if(
                in_state(BlenderTransformGizmoState::None).nor_eager(in_state(BlenderTransformGizmoState::Trackball))
        ));


        app.add_systems(OnExit(AxisState::Camera), reset_transform);
        app.add_systems(OnExit(AxisState::X), reset_transform);
        app.add_systems(OnExit(AxisState::Y), reset_transform);
        app.add_systems(OnExit(AxisState::Z), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneYZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXZ), reset_transform);
        app.add_systems(OnExit(AxisState::PlaneXY), reset_transform);

        app.add_systems(OnExit(OrientationState::Global), reset_transform);
        app.add_systems(OnExit(OrientationState::Local), reset_transform);
        app.add_systems(OnExit(OrientationState::View), reset_transform);

        app.add_systems(Last, handle_clicklist.run_if(
            in_state(BlenderTransformGizmoState::None)).after(switch_main_state)
        );

        app.add_systems(Update, draw_gizmo_axes); // not sure if it's best here
        app.add_systems(Startup, set_gizmo_settings);

        app.init_gizmo_group::<AxesGizmos>();
        app.add_observer(selectable);
        

    }
}


#[derive(Resource, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct SelectedEntity{
    pub entity: Entity,
    pub start_transform: Transform,
    pub start_vp: Vec2,
    pub accum_delta: Vec2,
}

impl Default for SelectedEntity{
    fn default() -> Self {
        Self{
            entity: Entity::PLACEHOLDER,
            start_transform: Transform::default(),
            start_vp: Vec2::ZERO,
            accum_delta: Vec2::ZERO,
        }
    }
}

#[derive(Resource, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct BlenderTransformKeybinds{
    pub translation_key: KeyCode,
    pub rotation_key: KeyCode,
    pub scale_key: KeyCode,
    pub x_axis_key: KeyCode,
    pub y_axis_key: KeyCode,
    pub z_axis_key: KeyCode,
    pub invert_key: KeyCode,
    pub grid_snap: KeyCode,
    pub precision: KeyCode,
    pub exit_key: KeyCode,
    pub confirm_key: KeyCode,
    
    //dont yet have a good way to handle these three.
    pub undo_redo: KeyCode,
    pub redo_modifier: KeyCode,
    pub modifier: KeyCode,
}

impl Default for BlenderTransformKeybinds{
    fn default() -> Self {
        Self{
            translation_key: KeyCode::KeyG,
            rotation_key: KeyCode::KeyR,
            scale_key: KeyCode::KeyS,
            x_axis_key: KeyCode::KeyX,
            y_axis_key: KeyCode::KeyY,
            z_axis_key: KeyCode::KeyZ,
            invert_key: KeyCode::ShiftLeft,
            grid_snap: KeyCode::ControlLeft,
            precision: KeyCode::ShiftLeft,
            exit_key: KeyCode::Escape,
            confirm_key: KeyCode::Enter,
            modifier: KeyCode::ControlLeft,
            undo_redo: KeyCode::KeyZ,
            redo_modifier: KeyCode::ShiftLeft,
        }
    }
}

#[derive(Resource, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct BlenderTransformSettings{
    pub default_orientation: OrientationState,
    pub translation_grid_snap: f32,
    pub rotation_grid_snap: f32,
    pub scale_grid_snap: f32,
    pub trackball_grid_snap: f32,
    pub translation_sensitivity: f32,
    pub rotation_sensitivity: f32,
    pub scale_sensitivity: f32,
    pub trackball_sensitivity: f32,
    pub precision_multiplier: f32,
}

impl Default for BlenderTransformSettings {
    fn default() -> Self {
        Self{
            default_orientation: OrientationState::Global,
            translation_grid_snap: 1.0,
            rotation_grid_snap: 5.0, //in degrees
            scale_grid_snap: 0.1,
            trackball_grid_snap: 5.0,
            translation_sensitivity: 1.0,
            rotation_sensitivity: 1.0,
            scale_sensitivity: 1.0,
            trackball_sensitivity: 1.0,
            precision_multiplier: 0.1,
        }
    }
}




#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States, Reflect)]
pub enum BlenderTransformGizmoState{
    #[default]
    None,  
    Translate,
    Rotate,
    Scale,
    Trackball,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States, Reflect)]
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States, Reflect)]
pub enum OrientationState{
    #[default]
    Global,
    Local,
    View,
}

#[derive(Resource, Clone, Reflect, Default)]
struct ClickList(
    Vec<Entity>,
);


fn selectable(
    click: On<Pointer<Click>>,
    mut clicklist: ResMut<ClickList>)
{
    clicklist.0.push(click.entity);
}


// was having trouble with entity selection because the window would be
// selected last, i think you can turn that off but then this would have
// to change again, and i don't really know how that would work.
fn handle_clicklist(
    mut clicklist: ResMut<ClickList>,
    mut selected_entity: ResMut<SelectedEntity>,
    t_q: Query<&GlobalTransform>,
    mut next_transform_state: ResMut<NextState<BlenderTransformGizmoState>>,
    window_q: Single<Entity, With<Window>>,
    mut commands: Commands,
) {
    let mut current = Entity::PLACEHOLDER;
    let mut transform = Transform::default();
    if clicklist.0.len() != 0 {
        for clicked_entity in &clicklist.0 {
            println!("clicked entity {}", clicked_entity);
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
        if selected_entity.entity != Entity::PLACEHOLDER {
            commands.entity(selected_entity.entity).try_remove::<OutlineVolume>();
        }
        selected_entity.entity = current;
        commands.entity(selected_entity.entity).try_insert(OutlineVolume{
            visible: true,
            width: 2.0,
            colour: Color::srgb(1.0, 1.0, 0.0),
        });
        selected_entity.start_transform = transform;
        next_transform_state.set(BlenderTransformGizmoState::None);
        clicklist.0.clear();

        
    }
    
}





pub(crate) fn switch_main_state(
    main_state: Res<State<BlenderTransformGizmoState>>,
    mut next_transform_state: ResMut<NextState<BlenderTransformGizmoState>>,
    mut next_axis_state: ResMut<NextState<AxisState>>,
    mut selected_entity: ResMut<SelectedEntity>,
    mut next_orientation_state: ResMut<NextState<OrientationState>>,
    mut actions: MessageWriter<Action>,
    t_q: Query<&GlobalTransform>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    keybinds: Res<BlenderTransformKeybinds>,
    settings: Res<BlenderTransformSettings>,
    mut clicklist: ResMut<ClickList>,

){
    type MainState = BlenderTransformGizmoState;
    if keyboard_input.just_pressed(keybinds.translation_key)  && *main_state.get() != MainState::Translate {
        next_transform_state.set(MainState::Translate);
        next_axis_state.set(AxisState::Camera);
        next_orientation_state.set(settings.default_orientation);
        

    }
    if keyboard_input.just_pressed(keybinds.rotation_key) && *main_state.get() != MainState::Trackball {
        if *main_state.get() == BlenderTransformGizmoState::Rotate {
            next_transform_state.set(MainState::Trackball);
            next_axis_state.set(AxisState::Camera);
            next_orientation_state.set(settings.default_orientation);

        } else {
            next_transform_state.set(MainState::Rotate);
            next_axis_state.set(AxisState::Camera);
            next_orientation_state.set(settings.default_orientation);


        }
    }
    if keyboard_input.just_pressed(keybinds.scale_key) && *main_state.get() != MainState::Scale {
        next_transform_state.set(MainState::Scale);
        next_axis_state.set(AxisState::Camera);
        next_orientation_state.set(settings.default_orientation);
    }
    if keyboard_input.just_pressed(keybinds.exit_key) {
        next_transform_state.set(MainState::None);
        next_axis_state.set(AxisState::Camera);
        next_orientation_state.set(settings.default_orientation);
    }
    if (keyboard_input.just_pressed(keybinds.confirm_key)  ||
        mouse_button_input.just_pressed(MouseButton::Left))
        && *main_state.get() != MainState::None {
        if let Ok(t) = t_q.get(selected_entity.entity) {

            let end = t.compute_transform();
            actions.write(Action {
                entity: selected_entity.entity,
                start_transform: selected_entity.start_transform,
                end_transform: end,
            });
            selected_entity.start_transform = end;
            
            next_transform_state.set(MainState::None);
            
            next_axis_state.set(AxisState::Camera);
            
            next_orientation_state.set(settings.default_orientation);
            
        }
        clicklist.0.clear();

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


