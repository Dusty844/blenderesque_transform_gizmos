use bevy::{app::{App, Plugin, Update}, camera::Camera, ecs::{hierarchy::ChildOf, schedule::IntoScheduleConfigs, system::{ParamSet, Query, Res, ResMut, Single}, query::With}, input::{mouse::AccumulatedMouseMotion}, math::Mat4, shape::InfinitePlane3d, state::{condition::in_state, state::{OnEnter, OnExit}}, transform::{components::{GlobalTransform, Transform}, helper::TransformHelper}};
#[cfg(feature = "axis")]
use bevy::math::{Dir3, Vec3};
#[cfg(any(feature = "axis", feature = "orientation"))]
use bevy::state::state::State;

#[cfg(feature = "numeric_input")]
use crate::numeric_input::NumericInput;
#[cfg(feature = "orientation")]
use crate::orientation::{OrientationState, orientation_basis};

#[cfg(feature = "axis")]
use crate::axis::AxisState;


use crate::{TransformState, BlenderTransformSettings, TransformOperation, SelectedEntity, helper::{reset_selected, reset_transform}, read_transform_intent};
#[cfg(feature = "axis")]
use crate::helper::find_best_dir;


pub(crate) struct BTGTranslationPlugin;

impl Plugin for BTGTranslationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(TransformState::Translate), reset_selected);

        app.add_systems(OnExit(TransformState::Translate), reset_transform);

        app.add_systems(Update,
            translation.run_if(
            in_state(TransformState::Translate))
        .before(read_transform_intent)
        .in_set(TransformOperation));
    }
}

fn translation(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut selected_entity: ResMut<SelectedEntity>,
    parent_q: Query<&ChildOf>,
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
        TransformHelper,
    )>,
    camera_s: Single<(&Camera, &GlobalTransform), With<crate::EditorCamera>>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,
    settings: Res<BlenderTransformSettings>,
    #[cfg(feature = "numeric_input")]
    number_buf: Res<NumericInput>,
){
    let parent_gt = if let Ok(parent) = parent_q.get(selected_entity.entity) {
        t_ps.p1().compute_global_transform(parent.0).unwrap_or_default()
    } else { 
        GlobalTransform::default()
    };

    let mut current_transform = selected_entity.start_transform;
    let current_world_pos = current_transform.translation;

    
    let (camera, camera_gt) = *camera_s;

    let Ok(centre) = camera.world_to_viewport(camera_gt, selected_entity.start_transform.translation) else { return; };
    

    let mut delta = mouse_motion.delta * settings.translation_sensitivity;

    if selected_entity.precision{
        delta *= settings.precision_multiplier;
    }
    
    selected_entity.accum_delta += delta;
        
    let Ok(ray) = camera.viewport_to_world(camera_gt, centre + selected_entity.accum_delta) else {
        return;
    };

    let cam_normal = camera_gt.forward();

    #[cfg(not(feature = "orientation"))]
    let orient_rot = selected_entity.start_transform.rotation;
    #[cfg(feature = "orientation")]
    let orient_rot = orientation_basis(
        *orientation_state.get(),
        selected_entity.start_transform.rotation,
        parent_gt.rotation(),
        camera_gt.rotation(),
    ); 

    #[cfg(not(feature = "axis"))]
    let normal = cam_normal;
    #[cfg(feature = "axis")]
    let normal = match axis_state.get() {
        
        AxisState::PlaneYZ => orient_rot * Dir3::X,
        AxisState::PlaneXZ => orient_rot * Dir3::Y,
        AxisState::PlaneXY => orient_rot * Dir3::Z,

        // Axis modes: rotate the perpendicular candidate set, then pick the best
        AxisState::X => {
            let candidates = [
                orient_rot * Dir3::Y,
                orient_rot * Dir3::NEG_Y,
                orient_rot * Dir3::Z,
                orient_rot * Dir3::NEG_Z,
            ];
            find_best_dir(cam_normal, candidates.to_vec())
        }
        AxisState::Y => {
            let candidates = [
                orient_rot * Dir3::X,
                orient_rot * Dir3::NEG_X,
                orient_rot * Dir3::Z,
                orient_rot * Dir3::NEG_Z,
            ];
            find_best_dir(cam_normal, candidates.to_vec())
        }
        AxisState::Z => {
            let candidates = [
                orient_rot * Dir3::X,
                orient_rot * Dir3::NEG_X,
                orient_rot * Dir3::Y,
                orient_rot * Dir3::NEG_Y,
            ];
            find_best_dir(cam_normal, candidates.to_vec())
        }

        _ => cam_normal,
    };

    let plane = InfinitePlane3d::new(normal);

    let Some(position) = ray.plane_intersection_point(current_world_pos, plane) else { return; };

    #[cfg(feature = "axis")]
    let mut offset = position - current_world_pos;
    #[cfg(not(feature = "axis"))]
    let offset = position - current_world_pos;


    #[cfg(feature = "axis")]
    match axis_state.get() {
        AxisState::X => {
            let local = orient_rot.inverse() * offset;
            offset = orient_rot * Vec3::new(local.x, 0.0, 0.0);
        }
        AxisState::Y => {
            let local = orient_rot.inverse() * offset;
            offset = orient_rot * Vec3::new(0.0, local.y, 0.0);
        }
        AxisState::Z => {
            let local = orient_rot.inverse() * offset;
            offset = orient_rot * Vec3::new(0.0, 0.0, local.z);
        }
        _ => {}
    }

    #[cfg(not(feature = "numeric_input"))]
    {
        current_transform.translation += offset;
    }

    #[cfg(feature = "numeric_input")]
    if number_buf.active && matches!(*axis_state.get(), AxisState::X | AxisState::Y | AxisState::Z) {
        current_transform.translation += numeric_translate(number_buf.delta.unwrap_or(0.0), *axis_state.get());
    } else {
        current_transform.translation += offset;
    }
    #[cfg(feature = "numeric_input")]
    let active = number_buf.active;

    #[cfg(not(feature = "numeric_input"))]
    let active = false;
    
    if selected_entity.snap && !active {
        let local_space = orient_rot.inverse() * (current_transform.translation - selected_entity.start_transform.translation);

        let stepped = (local_space / settings.translation_grid_snap).round() * settings.translation_grid_snap;

        current_transform.translation = selected_entity.start_transform.translation + orient_rot * stepped;
    }

    let parent_affine = parent_gt.affine().inverse();
    let new_affine = parent_affine * current_transform.compute_affine();
    let new_t = Transform::from_matrix(
        Mat4::from_mat3_translation(new_affine.matrix3.into(), new_affine.translation.into())
    );

        
    if let Ok((mut t, _)) = t_ps.p0().get_mut(selected_entity.entity) {
        *t = new_t;
    }
                
}

#[cfg(all(feature = "numeric_input", feature = "axis"))]
fn numeric_translate(delta: f32, state: AxisState) -> Vec3 {
    match state {
        AxisState::X => Vec3::X * delta,
        AxisState::Y => Vec3::Y * delta,
        AxisState::Z => Vec3::Z * delta,
        _ => Vec3::ZERO * delta,
    }
}
