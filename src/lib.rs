#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]

use bevy::prelude::*;

#[cfg(feature = "action_history")]
use crate::action_history::BTGActionHistoryPlugin;
#[cfg(feature = "action_history")]
#[cfg_attr(docsrs, doc(cfg(feature = "action_history")))]
pub use crate::action_history::{ActionHistory, ReversionIntent};
#[cfg(feature = "action_history")]
use crate::action_history::Action;
#[cfg(feature = "axis")]
use crate::axis::BTGAxisPlugin;
#[cfg(feature = "axis")]
#[cfg_attr(docsrs, doc(cfg(feature = "axis")))]
pub use crate::axis::{AxisIntent, AxisState};
#[cfg(feature = "gizmos")]
use crate::gizmos::{BTGGizmoPlugin};
#[cfg(feature = "input")]
use crate::input::{BTGInputPlugin};
#[cfg(feature = "input")]
#[cfg_attr(docsrs, doc(cfg(feature = "input")))]
pub use crate::input::BlenderTransformKeybinds;
#[cfg(feature = "numeric_input")]
use crate::numeric_input::BTGNumericInputPlugin;
#[cfg(feature = "numeric_input")]
#[cfg_attr(docsrs, doc(cfg(feature = "numeric_input")))]
pub use crate::numeric_input::NumericInput;
#[cfg(all(feature = "orientation", feature = "translation"))]
use crate::orientation::orientation_basis;
#[cfg(feature = "orientation")]
use crate::orientation::BTGOrientationPlugin;
#[cfg(feature = "orientation")]
#[cfg_attr(docsrs, doc(cfg(feature = "orientation")))]
pub use crate::orientation::{OrientationIntent, OrientationState};
#[cfg(feature = "rotation")]
use crate::{rotate::BTGRotationPlugin, helper::rotation_snap};
#[cfg(feature = "scale")]
use crate::scale::BTGScalePlugin;
#[cfg(feature = "trackball")]
use crate::{trackball::BTGTrackballPlugin, helper::trackball_snap};
#[cfg(feature = "translation")]
use crate::translate::BTGTranslationPlugin;

#[cfg(feature = "numeric_input")]
pub mod numeric_input;
#[cfg(feature = "action_history")]
pub mod action_history;
#[cfg(feature = "axis")]
pub mod axis;
#[cfg(feature = "gizmos")]
pub mod gizmos;
#[cfg(feature = "orientation")]
pub mod orientation;
#[cfg(feature = "rotation")]
mod rotate;
#[cfg(feature = "scale")]
mod scale;
#[cfg(feature = "trackball")]
mod trackball;
#[cfg(feature = "translation")]
mod translate;
#[cfg(feature = "input")]
pub mod input;

/// The system set in which all the operations live, any input you wish to do should be run before
/// this. and information gathering like the ui text function after.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TransformOperation;


pub(crate) mod helper;

pub struct BlenderTransformGizmoPlugin;

impl Plugin for BlenderTransformGizmoPlugin {
    fn build(&self, app: &mut App) {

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

        #[cfg(feature = "input")]
        app.add_plugins(BTGInputPlugin);

        
        app.insert_resource(SelectedEntity::default());
        app.insert_resource(BlenderTransformSettings::default());

        app.init_state::<TransformState>();
        app.add_message::<TransformIntent>();
        app.add_systems(PostUpdate, read_transform_intent);

        

    }
}

/// Tag component for the active editor camera 
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, Default, Component)]
pub struct EditorCamera;



/// Which entity the gizmos currently operate on, along with the state of the current operation.
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
pub struct SelectedEntity{
    /// The current selected entity, needs to be set if input is off.
    /// `entity == Entity::PLACEHOLDER` indicates that there is no selected entity, and is therefore
    /// what entity should be set to if nothing is selected.
    pub entity: Entity,
    /// World-space transform captured at the beginning of the operation. used internally
    pub start_transform: Transform,
    /// Cursor position captured at the beginning of the operation. used internally.
    pub start_vp: Vec2,
    /// Accumulated mouse delta, in the operations own units
    pub accum_delta: Vec2,
    /// Check for Grid snap, written by default in input, set this otherwise to enable grid snap in
    /// the current operation.
    pub snap: bool,
    /// Check for precision, written by default in input, set this otherwise to enable precision
    /// mode in the current operation
    pub precision: bool,
}

impl Default for SelectedEntity{
    fn default() -> Self {
        Self{
            entity: Entity::PLACEHOLDER,
            start_transform: Transform::default(),
            start_vp: Vec2::ZERO,
            accum_delta: Vec2::ZERO,
            snap: false,
            precision: false,
        }
    }
}




/// The global settings resource for the plugin
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Resource, Clone, Copy)]
pub struct BlenderTransformSettings{
    /// The orientation that operations start off as. requires the `orientation` feature.
    #[cfg(feature = "orientation")]
    pub default_orientation: OrientationState,
    /// To what value the translation will snap to under grid snap, 1.0 will force object to snap to
    /// the nearest whole number position (depending on the active orientation) 0.5 in 0.5m
    /// increments etc.
    #[cfg(feature = "translation")]
    pub translation_grid_snap: f32,
    /// The sensitivity of the mouse movement when translating, 0.5 will require the mouse to move
    /// twice as far (not accounting for the perspective)
    #[cfg(feature = "translation")]
    pub translation_sensitivity: f32,
    /// To what value the rotation will snap to under grid snap, 1.0 will force object to snap to
    /// the nearest whole degree, 0.5 in 0.5 degree increments etc.
    #[cfg(feature = "rotation")]
    pub rotation_grid_snap: f32,
    /// The sensitivity of the mouse movement when rotating, 0.5 will require the mouse to move
    /// twice as far (not accounting for the perspective)
    #[cfg(feature = "rotation")]
    pub rotation_sensitivity: f32,
    /// To what value the scale will snap to under grid snap, 1.0 will force object to snap to
    /// the nearest multiple of the current scale, 0.5 in half multiple increments etc.
    #[cfg(feature = "scale")]
    pub scale_grid_snap: f32,
    /// The sensitivity of the mouse movement when scaling, 0.5 will require the mouse to move
    /// twice as far (not accounting for the perspective)
    #[cfg(feature = "scale")]
    pub scale_sensitivity: f32,
    /// To what value the trackball rotation will snap to under grid snap, 1.0 will force object
    /// to snap to the nearest whole degree, 0.5 in 0.5 degree increments etc.
    #[cfg(feature = "trackball")]
    pub trackball_grid_snap: f32,
    /// The sensitivity of the mouse movement when under trackball rotation, 0.5 will require the
    /// mouse to move twice as far (not accounting for the perspective)
    #[cfg(feature = "trackball")]
    pub trackball_sensitivity: f32,
    /// the multiplier applied to the current operation sensitivity when the precision key is held.
    /// lower is more precise & bigger mouse movements needed.
    pub precision_multiplier: f32,
    /// The color of the outline around the selected object and ui dot.
    #[cfg(feature = "gizmos")]
    pub selected_color: Color,
    /// The size of the ui dot that appears on the selected object.
    #[cfg(feature = "gizmos")]
    pub selected_dot_size: f32,
    /// The color of the x axis gizmo
    #[cfg(all(feature = "axis", feature = "gizmos"))]
    pub x_axis_color: Color,
    /// The color of the y axis gizmo
    #[cfg(all(feature = "axis", feature = "gizmos"))]
    pub y_axis_color: Color,
    /// The color of the z axis gizmo
    #[cfg(all(feature = "axis", feature = "gizmos"))]
    pub z_axis_color: Color,

}

impl Default for BlenderTransformSettings {
    fn default() -> Self {
        Self{
            #[cfg(feature = "orientation")]
            default_orientation: OrientationState::Global,
            #[cfg(feature = "translation")]
            translation_grid_snap: 1.0,
            #[cfg(feature = "translation")]
            translation_sensitivity: 1.0,
            #[cfg(feature = "rotation")]
            rotation_grid_snap: 5.0, //in degrees
            #[cfg(feature = "rotation")]
            rotation_sensitivity: 1.0,
            #[cfg(feature = "scale")]
            scale_grid_snap: 0.1,
            #[cfg(feature = "scale")]
            scale_sensitivity: 1.0,
            #[cfg(feature = "trackball")]
            trackball_grid_snap: 5.0,
            #[cfg(feature = "trackball")]
            trackball_sensitivity: 0.5,
            precision_multiplier: 0.1,
            #[cfg(feature = "gizmos")]
            selected_color: Color::srgb(0.9, 0.8, 0.05),
            #[cfg(feature = "gizmos")]
            selected_dot_size: 3.0,
            #[cfg(all(feature = "axis", feature = "gizmos"))]
            x_axis_color: Color::oklcha(0.5232, 0.1404, 13.84, 1.0),
            #[cfg(all(feature = "axis", feature = "gizmos"))]
            y_axis_color: Color::oklcha(0.5050, 0.1315, 145.0, 1.0),
            #[cfg(all(feature = "axis", feature = "gizmos"))]
            z_axis_color: Color::oklcha(0.4847, 0.1249, 253.08, 1.0),
        }
    }
}


/// The current active operation, fine to read, but shouldn't be set, instead use `TransformIntent`,
/// which handles the numeric input and action history. Otherwise self-explanatory.
#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum TransformState{
    #[default]
    None,  
    Translate,
    Rotate,
    Scale,
    Trackball,
}

/// A request to start, confirm or end the current operation, used by input, and should be used if
/// you aim to replace input.
#[derive(Clone, Copy, Message)]
pub enum TransformIntent{
    Start(TransformState),
    Confirm,
    Exit
}

fn read_transform_intent(
    mut intent_m: PopulatedMessageReader<TransformIntent>,
    mut next_main_state: ResMut<NextState<TransformState>>,
    t_q: TransformHelper,
    #[cfg(feature = "action_history")]
    mut actions: MessageWriter<Action>,
    #[cfg(feature = "numeric_input")]
    mut number_buf: ResMut<NumericInput>,
    mut selected_entity: ResMut<SelectedEntity>,

){
    for intent in intent_m.read() {
        
        let target = selected_entity.entity;
        match *intent {
            TransformIntent::Start(main_state) => {
                if selected_entity.entity != Entity::PLACEHOLDER {
                    next_main_state.set(main_state);
                }
            },
            TransformIntent::Confirm => {
                if selected_entity.entity != Entity::PLACEHOLDER {
                    if let Ok(t) = t_q.compute_global_transform(target) {
                        let end = t.compute_transform();
                        #[cfg(feature = "action_history")]
                        if selected_entity.start_transform != end {
                            actions.write(Action {
                                entity: selected_entity.entity,
                                start_transform: selected_entity.start_transform,
                                end_transform: end,
                            });
                            
                        }
                        selected_entity.start_transform = end;

                        
                    }
                    #[cfg(feature = "numeric_input")]
                    if number_buf.active
                    {
                        number_buf.active = false;
                        number_buf.input.clear();   
                    }
                    next_main_state.set(TransformState::None);
                }
            },
            TransformIntent::Exit => {
                #[cfg(feature = "numeric_input")]
                if number_buf.active
                {
                    number_buf.active = false;
                    number_buf.input.clear();   
                }else {
                    next_main_state.set(TransformState::None);
                }

                #[cfg(not(feature = "numeric_input"))]
                next_main_state.set(TransformState::None);
            }
        }
    }
    
}

/// The plugin which spawns the pill shaped info box at the top of the screen. if you want to swap
/// out one of the functions, i would suggest not using this, or atleast just copying it.
///
/// If you don't like the ui itself but want the text, just put the `InfoText` tag component onto
/// your own text box and add the monster `update_info_text` function to update.
pub struct BTGInfoWindowPlugin;

impl Plugin for BTGInfoWindowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, ui.spawn());
        app.add_systems(Update, update_info_text.after(TransformOperation));
    }
}

/// The tag component for the text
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


/// The bsn to spawn the pill, probably better to just make your own and put the `InfoText` tag
/// component on the text.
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
/// The function which keeps the ui at the top of the screen updated. if you want the text
/// but don't like the default ui, then you will have to add this function to update after the
/// `TransformOperation` system set, and add the tag component `InfoText` to an entity with a
/// text component.
pub fn update_info_text(
    mut text: Single<&mut Text, With<InfoText>>,
    main_state: Res<State<TransformState>>,
    #[cfg(all(feature = "axis",
        any(feature = "translation", feature = "rotation", feature = "scale")
    ))]
    axis_state: Res<State<AxisState>>,
    #[cfg(all(feature = "orientation",
        any(feature = "translation", feature = "rotation", feature = "scale")
    ))]
    orientation_state: Res<State<OrientationState>>,
    #[cfg(feature = "numeric_input")]
    num_buf: Res<NumericInput>,
    selected: Res<SelectedEntity>,
    #[cfg(all(feature = "translation", feature = "orientation"))]
    camera_s: Single<&GlobalTransform, With<EditorCamera>>,
    #[cfg(all(feature = "translation", feature = "orientation"))]
    parent_q: Query<&ChildOf>,
    #[cfg(any(feature = "translation", feature = "scale"))]
    t: TransformHelper,
    #[cfg(any(feature = "rotation", feature = "trackball"))]
    settings: Res<BlenderTransformSettings>,
) {
    text.0.clear();
    if selected.entity == Entity::PLACEHOLDER {
        return;
    }
    #[cfg(all(feature = "translation", feature = "orientation"))]
    let parent_rot = match parent_q.get(selected.entity) {
        Ok(parent) => t.compute_global_transform(parent.0)
            .map(|g| g.rotation())
            .unwrap_or(Quat::IDENTITY),
        Err(_) => Quat::IDENTITY,
    };

    #[cfg(all(feature = "orientation", feature = "translation"))]
    let p_r = orientation_basis(
        *orientation_state.get(),
        selected.start_transform.rotation,
        parent_rot,
        camera_s.rotation(),
    );
        
    #[cfg(all(feature = "orientation",
        any(feature = "translation", feature = "rotation", feature = "scale")
    ))]
    let ori_str = match *orientation_state.get(){
            OrientationState::Global => "global",
            OrientationState::Local => "local",
            OrientationState::View => "view",
            OrientationState::Parent => "parent",
        };
    
    #[cfg(all(
        not(feature = "orientation"),
        any(
            feature = "translation",
            feature = "rotation",
            feature = "scale"
        )
    ))]
    let ori_str = "local";
    

    #[cfg(all(feature = "axis",
        any(feature = "translation", feature = "rotation", feature = "scale")
    ))]
    let single_axis = match *axis_state.get() {
        AxisState::X => Some(0),
        AxisState::Y => Some(1),
        AxisState::Z => Some(2),
        AxisState::PlaneYZ => Some(3),
        AxisState::PlaneXZ => Some(4),
        AxisState::PlaneXY => Some(5),

        _ => None,
    };
    #[cfg(all(not(feature = "axis"),
        any(feature = "translation", feature = "rotation", feature = "scale")
    ))]
    let single_axis: Option<usize> = None;

    #[cfg(feature = "numeric_input")]
    if num_buf.active {
        text.0.push('[');
        text.0.push_str(&num_buf.input);
        text.0.push_str("]: ");
    }

    match *main_state.get() {
        #[cfg(feature = "translation")]
        TransformState::Translate => {
            #[cfg(not(feature = "orientation"))]
            let p_r = selected.start_transform.rotation;
            let Ok(current) = t.compute_global_transform(selected.entity) else { return; };
            let delta = p_r.inverse() * (current.translation() - selected.start_transform.translation);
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
        #[cfg(feature = "rotation")]
        TransformState::Rotate => {

            let mut angle = selected.accum_delta.x;
            let step = settings.rotation_grid_snap.to_radians();
            rotation_snap(&mut angle, step, selected.snap);
            angle = angle.to_degrees();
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
        #[cfg(feature = "scale")]
        TransformState::Scale => {
            let Ok(current) = t.compute_global_transform(selected.entity) else { return; };
            let ratio = current.scale() / selected.start_transform.scale.max(Vec3::splat(1e-6));
            match single_axis {
                Some(0) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} X", ratio.x)),
                Some(1) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} Y", ratio.y)),
                Some(2) => text.0.push_str(&format!("Scale: {:.3} along {ori_str} Z", ratio.z)),
                Some(3) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} X", ratio.y, ratio.z)),
                Some(4) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} Y", ratio.x, ratio.z)),
                Some(5) => text.0.push_str(&format!("Scale: {:.3} : {:.3} locking {ori_str} Z", ratio.x, ratio.y)),

                _ => text.0.push_str(&format!(
                    "Scale: {:.3}",
                    ratio.x
                )),
            }
        }
        #[cfg(feature = "trackball")]
        TransformState::Trackball => {
            // mirrors trackball.rs: the snapped copy is what gets applied,
            // accum_delta itself stays unquantised
            let mut angle = selected.accum_delta;
            let step = settings.trackball_grid_snap.to_radians();
            trackball_snap(&mut angle, step, selected.snap);
            text.0.push_str(&format!(
                "Trackball: {:.2} {:.2}",
                angle.x.to_degrees(),
                angle.y.to_degrees()
            ));
        }
        _ => {}
    }
}
