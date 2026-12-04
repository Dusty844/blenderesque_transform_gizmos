use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use crate::{TransformState, BlenderTransformSettings, EditorCamera, TransformOperation, SelectedEntity, helper::{reset_selected, reset_transform, rotation_snap}, read_transform_intent};
#[cfg(feature = "axis")]
use crate::helper::find_best_dir;

#[cfg(feature = "numeric_input")]
use crate::numeric_input::NumericInput;
#[cfg(all(feature = "axis", feature = "orientation"))]
use crate::orientation::{OrientationState, orientation_basis};
#[cfg(feature = "axis")]
use crate::axis::AxisState;


pub(crate) struct BTGRotationPlugin;

impl Plugin for BTGRotationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(TransformState::Rotate), reset_selected);

        app.add_systems(OnExit(TransformState::Rotate), reset_transform);

        app.add_systems(Update,
            rotation.run_if(in_state(TransformState::Rotate))
                .before(read_transform_intent)
                .in_set(TransformOperation));

    }
}


fn rotation(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut selected_entity: ResMut<SelectedEntity>,
    parent_q: Query<&ChildOf>,
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
        TransformHelper,
    )>,
    camera_s: Single<(&Camera, &GlobalTransform), With<EditorCamera>>,
    window: Single<&Window>,
    settings: Res<BlenderTransformSettings>,
    #[cfg(feature = "numeric_input")]
    number_buf: Res<NumericInput>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(all(feature = "axis", feature = "orientation"))]
    orientation_state: Res<State<OrientationState>>,


) {
    let parent_gt = if let Ok(parent) = parent_q.get(selected_entity.entity) {
        t_ps.p1().compute_global_transform(parent.0).unwrap_or_default()
    } else {
        GlobalTransform::default()
    };

    let mut current_transform = selected_entity.start_transform;
    
    let (camera, camera_gt) = *camera_s;

    let Ok(centre) = camera.world_to_viewport(camera_gt, selected_entity.start_transform.translation) else { return; };

    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let prev_cursor_pos = cursor_pos - mouse_motion.delta;

    let v0 = prev_cursor_pos - centre;
    let v1 = cursor_pos - centre;

   

    let mut delta = v0.perp_dot(v1).atan2(v0.dot(v1)) * settings.rotation_sensitivity;

    if selected_entity.precision{
        delta *= settings.precision_multiplier;
    }

    selected_entity.accum_delta.x += delta;

    
    // rotate.rs — the gate stays all(axis, _) because orient_rot only feeds the axis branch
    #[cfg(all(feature = "axis", not(feature = "orientation")))]
    let orient_rot = selected_entity.start_transform.rotation;
    #[cfg(all(feature = "axis", feature = "orientation"))]
    let orient_rot = orientation_basis(
        *orientation_state.get(),
        current_transform.rotation,
        parent_gt.rotation(),
        camera_gt.rotation(),
    );


    #[cfg(not(feature = "axis"))]
    let axis = camera_gt.forward();
    #[cfg(feature = "axis")]
    let axis = match axis_state.get() {
        AxisState::Camera => camera_gt.forward(),
        AxisState::X | AxisState::PlaneYZ => {
            let candidates = [orient_rot * Dir3::X, orient_rot * Dir3::NEG_X];
            find_best_dir(camera_gt.forward(), candidates.to_vec())
        }
        AxisState::Y | AxisState::PlaneXZ => {
            let candidates = [orient_rot * Dir3::Y, orient_rot * Dir3::NEG_Y];
            find_best_dir(camera_gt.forward(), candidates.to_vec())
        }
        AxisState::Z | AxisState::PlaneXY => {
            let candidates = [orient_rot * Dir3::Z, orient_rot * Dir3::NEG_Z];
            find_best_dir(camera_gt.forward(), candidates.to_vec())
        }
    };


    #[cfg(not(feature = "numeric_input"))]
    let mut angle = selected_entity.accum_delta.x;

    #[cfg(feature = "numeric_input")]
    let mut angle = if number_buf.active {
        number_buf.delta.unwrap_or(0.0).to_radians()
    } else {
        selected_entity.accum_delta.x
    };

    #[cfg(not(feature = "numeric_input"))]
    let active = false;
    #[cfg(feature = "numeric_input")]
    let active = number_buf.active;
    let step = settings.rotation_grid_snap.to_radians();
    let snap = selected_entity.snap && !active;
    
    rotation_snap(&mut angle, step, snap);

    current_transform.rotate_axis(axis, angle);


    let parent_affine = parent_gt.affine().inverse();
    let new_affine = parent_affine * current_transform.compute_affine();
    let new_t = Transform::from_matrix(
        Mat4::from_mat3_translation(new_affine.matrix3.into(), new_affine.translation.into())
    );

        
    if let Ok((mut t, _)) = t_ps.p0().get_mut(selected_entity.entity) {
        *t = new_t;
    }
        
    
}
