use bevy::prelude::*;
#[cfg(feature = "gizmos")]
use bevy_mod_outline::OutlineVolume;

#[cfg(feature = "action_history")]
use crate::action_history::{Action, BTGActionHistoryPlugin};
use crate::axis::AxisState;
#[cfg(feature = "axis")]
use crate::axis::{BTGAxisPlugin};
#[cfg(feature = "gizmos")]
use crate::gizmos::{BTGGizmoPlugin, Dot};
#[cfg(feature = "numeric_input")]
use crate::numeric_input::{BTGNumericInputPlugin, NumericInput};
#[cfg(feature = "orientation")]
use crate::orientation::{BTGOrientationPlugin, OrientationState, translate_p_r};
#[cfg(feature = "rotation")]
use crate::rotate::BTGRotationPlugin;
#[cfg(feature = "scale")]
use crate::scale::BTGScalePlugin;
#[cfg(feature = "trackball")]
use crate::trackball::BTGTrackballPlugin;
#[cfg(feature = "translation")]
use crate::translate::BTGTranslationPlugin;

#[cfg(feature = "numeric_input")]
mod numeric_input;
#[cfg(feature = "action_history")]
mod action_history;
#[cfg(feature = "axis")]
mod axis;
#[cfg(feature = "gizmos")]
pub mod gizmos;
#[cfg(feature = "orientation")]
mod orientation;
#[cfg(feature = "rotation")]
mod rotate;
#[cfg(feature = "scale")]
mod scale;
#[cfg(feature = "trackball")]
mod trackball;
#[cfg(feature = "translation")]
mod translate;



pub(crate) mod helper;

pub struct BlenderTransformGizmoPlugin;

impl Plugin for BlenderTransformGizmoPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeshPickingPlugin);

        #[cfg(feature = "translation")]
        app.add_plugins(BTGTranslationPlugin);
        
        #[cfg(feature = "rotation")]
        app.add_plugins(BTGRotationPlugin);
        
        #[cfg(feature = "scale")]
        app.add_plugins(BTGScalePlugin);
        
        #[cfg(feature = "trackball")]
        app.add_plugins(BTGTrackballPlugin);
        
        #[cfg(feature = "axis")]
        app.add_plugins(BTGAxisPlugin);
        
        #[cfg(feature = "orientation")]
        app.add_plugins(BTGOrientationPlugin);
        
        #[cfg(feature = "action_history")]
        app.add_plugins(BTGActionHistoryPlugin);
        
        #[cfg(feature = "numeric_input")]
        app.add_plugins(BTGNumericInputPlugin);
        
        #[cfg(feature = "gizmos")]
        app.add_plugins(BTGGizmoPlugin);

        
        app.insert_resource(ClickList::default());
        app.insert_resource(SelectedEntity::default());
        app.insert_resource(BlenderTransformSettings::default());
        app.insert_resource(BlenderTransformKeybinds::default());

        app.init_state::<BlenderTransformGizmoState>();
        app.add_systems(Update, switch_main_state);
        
        app.add_systems(Last, handle_clicklist.run_if(
            in_state(BlenderTransformGizmoState::None)).after(switch_main_state)
        );

        app.add_observer(selectable);
        

    }
}

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, Default, Component)]
pub struct EditorCamera;

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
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

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
pub struct BlenderTransformSettings{
    #[cfg(feature = "orientation")]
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
    pub selected_color: Color,
    pub selected_dot_size: f32,
    #[cfg(feature = "axis")]
    pub x_axis_color: Color,
    #[cfg(feature = "axis")]
    pub y_axis_color: Color,
    #[cfg(feature = "axis")]
    pub z_axis_color: Color,

}

impl Default for BlenderTransformSettings {
    fn default() -> Self {
        Self{
            #[cfg(feature = "orientation")]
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
            selected_color: Color::srgb(0.9, 0.8, 0.05),
            selected_dot_size: 3.0,
            #[cfg(feature = "axis")]
            x_axis_color: Color::oklcha(0.5232, 0.1404, 13.84, 1.0),
            #[cfg(feature = "axis")]
            y_axis_color: Color::oklcha(0.5050, 0.1315, 145.0, 1.0),
            #[cfg(feature = "axis")]
            z_axis_color: Color::oklcha(0.4847, 0.1249, 253.08, 1.0),
        }
    }
}




#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum BlenderTransformGizmoState{
    #[default]
    None,  
    Translate,
    Rotate,
    Scale,
    Trackball,
}



#[derive(Resource, Clone, Reflect, Default)]
struct ClickList(
    Vec<Entity>,
);


fn selectable(
    click: On<PointerClick>,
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







pub(crate) fn switch_main_state(
    main_state: Res<State<BlenderTransformGizmoState>>,
    mut next_transform_state: ResMut<NextState<BlenderTransformGizmoState>>,
    mut selected_entity: ResMut<SelectedEntity>,
    t_q: Query<&GlobalTransform>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    keybinds: Res<BlenderTransformKeybinds>,
    mut clicklist: ResMut<ClickList>,
    #[cfg(feature = "action_history")]
    mut actions: MessageWriter<Action>,
    #[cfg(feature = "numeric_input")]
    mut number_buf: ResMut<NumericInput>,

){
    type MainState = BlenderTransformGizmoState;
    if keyboard_input.just_pressed(keybinds.translation_key)  && *main_state.get() != MainState::Translate {
        next_transform_state.set(MainState::Translate);
        

    }
    if keyboard_input.just_pressed(keybinds.rotation_key) && *main_state.get() != MainState::Trackball {
        if *main_state.get() == BlenderTransformGizmoState::Rotate {
            next_transform_state.set(MainState::Trackball);

        } else {
            next_transform_state.set(MainState::Rotate);

        }
    }
    if keyboard_input.just_pressed(keybinds.scale_key) && *main_state.get() != MainState::Scale {
        next_transform_state.set(MainState::Scale);
    }
    if keyboard_input.just_pressed(keybinds.exit_key) {
        #[cfg(feature = "numeric_input")]
        if number_buf.active
        {
            number_buf.active = false;
            number_buf.input.clear();   
    
        }else {
            next_transform_state.set(MainState::None);
        }

        #[cfg(not(feature = "numeric_input"))]
        next_transform_state.set(MainState::None);

    }
    if (keyboard_input.just_pressed(keybinds.confirm_key)  ||
        mouse_button_input.just_pressed(MouseButton::Left))
        && *main_state.get() != MainState::None {
        if let Ok(t) = t_q.get(selected_entity.entity) {

            let end = t.compute_transform();
            #[cfg(feature = "action_history")]
            actions.write(Action {
                entity: selected_entity.entity,
                start_transform: selected_entity.start_transform,
                end_transform: end,
            });
            selected_entity.start_transform = end;
            
            next_transform_state.set(MainState::None);

            #[cfg(feature = "numeric_input")]
            if number_buf.active
            {
                number_buf.active = false;
                number_buf.input.clear();   
            }
            
        }
        clicklist.0.clear();

    }
    
}

pub struct BTGInfoWindowPlugin;

impl Plugin for BTGInfoWindowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, ui.spawn());
        app.add_systems(Update, update_info_text.after(switch_main_state));
    }
}

#[derive(Component, Clone, Copy, Default)]
pub struct InfoText;

fn ui() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Center,
            column_gap: px(5),
            padding: px(20),
        }
        Pickable::IGNORE
        Children [
            @info_pill()
        ]
    }
}

pub fn info_pill() -> impl Scene {
    bsn! {
        Node{
            min_width: px(60),
            min_height: px(16),
            border_radius: BorderRadius::all(px(5))
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(10), px(2)),

        }
        BackgroundColor(Color::srgb(0.15, 0.16, 0.18))
        Children [
            Text
            TextLayout::no_wrap()
            InfoText
            TextFont {
                font_size: px(10),
            }
        ]
    }
}

//not sure if im proud of this monster but it does the job.
pub fn update_info_text(
    mut text: Single<&mut Text, With<InfoText>>,
    main_state: Res<State<BlenderTransformGizmoState>>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,
    #[cfg(feature = "numeric_input")]
    num_buf: Res<NumericInput>,
    selected: Res<SelectedEntity>,
    camera_s: Single<&GlobalTransform, With<EditorCamera>>,
    parent_q: Query<&ChildOf>,
    t: TransformHelper,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    settings: Res<BlenderTransformSettings>,
    keybinds: Res<BlenderTransformKeybinds>,
) {
    text.0.clear();
    if selected.entity == Entity::PLACEHOLDER {
        return;
    }

    let Ok(current) = t.compute_global_transform(selected.entity) else { return; };
    let start = selected.start_transform;

    let parent_rot = match parent_q.get(selected.entity) {
        Ok(parent) => t.compute_global_transform(parent.0)
            .map(|g| g.rotation())
            .unwrap_or(Quat::IDENTITY),
        Err(_) => Quat::IDENTITY,
    };

    #[cfg(feature = "orientation")]
    let p_r = translate_p_r(*orientation_state.get(), parent_rot, camera_s.rotation());
    #[cfg(feature = "orientation")]
    let ori_str = match *orientation_state.get(){
            OrientationState::Global => "global",
            OrientationState::Local => "local",
            OrientationState::View => "view",
        };
    
    #[cfg(not(feature = "orientation"))]
    let p_r = parent_rot;
    #[cfg(not(feature = "orientation"))]
    let ori_str = "local";
    

    #[cfg(feature = "axis")]
    let single_axis = match *axis_state.get() {
        AxisState::X => Some(0),
        AxisState::Y => Some(1),
        AxisState::Z => Some(2),
        AxisState::PlaneYZ => Some(3),
        AxisState::PlaneXZ => Some(4),
        AxisState::PlaneXY => Some(5),

        _ => None,
    };
    #[cfg(not(feature = "axis"))]
    let single_axis: Option<usize> = None;

    #[cfg(feature = "numeric_input")]
    if num_buf.active {
        text.0.push('[');
        text.0.push_str(&num_buf.input);
        text.0.push_str("]: ");
    }

    match *main_state.get() {
        BlenderTransformGizmoState::Translate => {
            let delta = p_r.inverse() * (current.translation() - start.translation);
            match single_axis {
                Some(0) => text.0.push_str(&format!("D: {:.3}m along {ori_str} X", delta.x)),
                Some(1) => text.0.push_str(&format!("D: {:.3}m along {ori_str} Y", delta.y, )),
                Some(2) => text.0.push_str(&format!("D: {:.3}m along {ori_str} Z", delta.z)),
                Some(3) => text.0.push_str(&format!("D: {:.3} m D: {:.3} m ({:.4} m) locking {ori_str} X", delta.y, delta.z, delta.length())),
                Some(4) => text.0.push_str(&format!("D: {:.3} m D: {:.3} m ({:.4} m) locking {ori_str} Y", delta.x, delta.z, delta.length())),
                Some(5) => text.0.push_str(&format!("D: {:.3} m D: {:.3} m ({:.4} m) locking {ori_str} Z", delta.x, delta.y, delta.length())),
                _ => text.0.push_str(&format!(
                    "Dx: {:.3} Dy: {:.3} Dz: {:.3} ({:.4} m)",
                    delta.x, delta.y, delta.z, delta.length()
                )),
            }
        }
        BlenderTransformGizmoState::Rotate => {
            let mut angle = selected.accum_delta.x.to_degrees();
            if keyboard_input.pressed(keybinds.grid_snap) {
                let snap = settings.rotation_grid_snap.to_radians();
                angle = (angle / snap).round() * snap;
            }
            match single_axis{
                Some(0) => text.0.push_str(&format!("Rotate: {angle:.3} along {ori_str} X")),
                Some(1) => text.0.push_str(&format!("Rotate: {angle:.3} along {ori_str} Y")),
                Some(2) => text.0.push_str(&format!("Rotate: {angle:.3} along {ori_str} Z")),
                Some(3) => text.0.push_str(&format!("Rotate: {angle:.3} locking {ori_str} X")),
                Some(4) => text.0.push_str(&format!("Rotate: {angle:.3} locking {ori_str} Y")),
                Some(5) => text.0.push_str(&format!("Rotate: {angle:.3} locking {ori_str} Z")),
                _ => text.0.push_str(&format!("Rotate: {angle:.3}")),


    
            }
        }
        BlenderTransformGizmoState::Scale => {
            let ratio = current.scale() / start.scale.max(Vec3::splat(1e-6));
            match single_axis {
                Some(0) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} X", ratio.x)),
                Some(1) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} Y", ratio.y)),
                Some(2) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} Z", ratio.z)),
                Some(3) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} X", ratio.y, ratio.z)),
                Some(4) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} Y", ratio.x, ratio.z)),
                Some(5) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} Z", ratio.x, ratio.y)),

                _ => text.0.push_str(&format!(
                    "Scale: {:.3}",
                    ratio.length()
                )),
            }
        }
        BlenderTransformGizmoState::Trackball => {
            // mirrors trackball.rs: the snapped copy is what gets applied,
            // accum_delta itself stays unquantised
            let mut angle = selected.accum_delta;
            if keyboard_input.pressed(keybinds.grid_snap) {
                let snap = settings.trackball_grid_snap.to_radians();
                angle = (angle / snap).round() * snap;
            }
            text.0.push_str(&format!(
                "Trackball: {:.2} {:.2}",
                angle.x.to_degrees(),
                angle.y.to_degrees()
            ));
        }
        BlenderTransformGizmoState::None => {}
    }
}
