use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

#[cfg(feature = "numeric_input")]
use crate::numeric_input::NumericInput;
#[cfg(feature = "orientation")]
use crate::orientation::{OrientationState, orientation_basis};
#[cfg(feature = "axis")]
use crate::axis::AxisState;

use crate::{TransformState, BlenderTransformSettings, EditorCamera, TransformOperation, SelectedEntity, helper::{reset_selected, reset_transform}, read_transform_intent};

pub(crate) struct BTGScalePlugin;

impl Plugin for BTGScalePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(TransformState::Scale), reset_selected);

        app.add_systems(OnExit(TransformState::Scale), reset_transform);

        app.add_systems(Update,
            scaling.run_if(
                in_state(TransformState::Scale))
            .before(read_transform_intent)
            .in_set(TransformOperation));
    }
}

fn scaling(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut selected_entity: ResMut<SelectedEntity>,
    parent_q: Query<&ChildOf>,
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
        TransformHelper,
    )>,
    window: Single<&Window>,
    camera_s: Single<(&Camera, &GlobalTransform), With<EditorCamera>>,
    settings: Res<BlenderTransformSettings>,

    #[cfg(feature = "numeric_input")]
    number_buf: Res<NumericInput>,
    #[cfg(feature = "axis")]
    axis_state: Res<State<AxisState>>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,

){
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

    let obj_to_start = (selected_entity.start_vp - centre).normalize();

    if selected_entity.precision{

        let dot = obj_to_start.dot(mouse_motion.delta.normalize_or_zero());

        let mut delta = mouse_motion.delta.length() * settings.scale_sensitivity
            * settings.precision_multiplier * 0.01;




        if dot.is_sign_negative() {
            delta *= -1.0;
        }
        
        selected_entity.accum_delta.x += delta;

        
    }else{
        let dir2 = (cursor_pos - centre).normalize_or_zero();

        let sign = obj_to_start.dot(dir2);
        
        let dist = (cursor_pos - centre).length();
        let prev_dist = (prev_cursor_pos - centre).length();

        let mut delta = dist / prev_dist;

        if !(prev_dist == 0.0) {
        
            let prev = selected_entity.accum_delta.x;

            let next = prev * delta;
    
            let diff = next - prev;

            delta = diff * settings.scale_sensitivity;
            selected_entity.accum_delta.x += delta;

            // blender does this for some reason, it's not super important, but i
            // figured it's there for a reason beyond what i currently
            // understand, so i'll just put it in.
            if sign.is_sign_negative() {
                selected_entity.accum_delta.x *= -1.0;
            }
        }

    }

    #[cfg(feature = "numeric_input")]
    let mut factor = selected_entity.accum_delta.x;
    #[cfg(not(feature = "numeric_input"))]
    let factor = selected_entity.accum_delta.x;

    #[cfg(feature = "numeric_input")]
    if number_buf.active  && !number_buf.input.is_empty(){
        factor = number_buf.delta.unwrap_or(1.0);
    };
        
    
    #[cfg(not(feature = "orientation"))]
    let orient_rot = current_transform.rotation;
    #[cfg(feature = "orientation")]
    let orient_rot = orientation_basis(*orientation_state.get(), current_transform.rotation, parent_gt.rotation(), camera_gt.rotation());
    
    #[cfg(not(feature = "axis"))]
    let mut k = Vec3::splat(factor);
    #[cfg(feature = "axis")]
    let mut k = match axis_state.get() {
        AxisState::X => vec3(factor, 1.0, 1.0),
        AxisState::Y => vec3(1.0, factor, 1.0),
        AxisState::Z => vec3(1.0, 1.0, factor),
        AxisState::PlaneYZ => vec3(1.0, factor, factor),
        AxisState::PlaneXZ => vec3(factor, 1.0, factor),
        AxisState::PlaneXY => vec3(factor, factor, 1.0),
        _ => Vec3::splat(factor),
    };

    #[cfg(not(feature = "numeric_input"))]
    let active = false;
    #[cfg(feature = "numeric_input")]
    let active = number_buf.active;

    // locking k instead of scale is probably the better idea, we do
    // all this stuff between then to deal with shear, it would be a pain to
    // reintroduce it.
    if selected_entity.snap && !active{
        k = (k/settings.scale_grid_snap).round() * settings.scale_grid_snap;
    }

    // World-space 
    let f = Mat3::from_quat(orient_rot);
    let g = f * Mat3::from_diagonal(k) * f.transpose();

    // Object's current linear part
    let m = Mat3::from_quat(current_transform.rotation)
        * Mat3::from_diagonal(current_transform.scale);

    let m2 = g * m;
    let signs = current_transform.scale.signum();
     
    current_transform.scale = vec3(
        m2.x_axis.length(),
        m2.y_axis.length(),
        m2.z_axis.length(),
    ) * signs;

    let parent_affine = parent_gt.affine().inverse();
    let new_affine = parent_affine * current_transform.compute_affine();
    let new_t = Transform::from_matrix(
        Mat4::from_mat3_translation(new_affine.matrix3.into(), new_affine.translation.into())
    );

        
    if let Ok((mut t, _)) = t_ps.p0().get_mut(selected_entity.entity) {
        *t = new_t;
    }

}
