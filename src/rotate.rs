use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use crate::{AxisState, BlenderTransformGizmoState, BlenderTransformKeybinds, BlenderTransformSettings, EditorCamera, OrientationState, SelectedEntity, helper::{find_best_dir, reset_selected, reset_transform}, orientation::orientation_rotation, switch_main_state};

pub(crate) struct BTGRotationPlugin;

impl Plugin for BTGRotationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(BlenderTransformGizmoState::Rotate), reset_selected);

        app.add_systems(OnExit(BlenderTransformGizmoState::Rotate), reset_transform);

        app.add_systems(Update,
            rotation.run_if(in_state(BlenderTransformGizmoState::Rotate)).before(switch_main_state)
);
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
    axis_state: Res<State<AxisState>>,
    orientation_state: Res<State<OrientationState>>,
    window: Single<&Window>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    settings: Res<BlenderTransformSettings>,
    keybinds: Res<BlenderTransformKeybinds>,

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

    if keyboard_input.pressed(keybinds.precision){
        delta *= settings.precision_multiplier;
    }

    selected_entity.accum_delta.x += delta;
    

    let orient_rot = orientation_rotation(orientation_state.get(), &parent_gt, camera_gt);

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
    let snap = settings.rotation_grid_snap.to_radians();

    let mut angle = selected_entity.accum_delta.x;

    if keyboard_input.pressed(keybinds.grid_snap){
        angle = (angle / snap).round() * snap;
    }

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
