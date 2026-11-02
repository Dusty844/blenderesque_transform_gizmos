use bevy::prelude::*;

use crate::{AxisState, BlenderTransformGizmoState, BlenderTransformSettings, OrientationState, SelectedEntity};

pub(crate) fn find_best_dir(
    camera: Dir3,
    possible_normals: Vec<Dir3>,
) -> Dir3{
    let mut current = possible_normals[0];
    let mut dot = camera.dot(possible_normals[0].as_vec3());

    for i in 1..possible_normals.len() {
        let new_dot = camera.dot(possible_normals[i].as_vec3());
        if new_dot > dot {
            current = possible_normals[i];
            dot = new_dot;
        }
    }
    return current;
}

pub(crate) fn orientation_rotation(
    orientation: &OrientationState,
    parent_gt: &GlobalTransform,
    camera_gt: &GlobalTransform,
) -> Quat {
    match orientation {
        OrientationState::Local => parent_gt.rotation(),
        OrientationState::Global => Quat::IDENTITY,
        OrientationState::View => camera_gt.rotation(),
    }
}


pub(crate) fn cycle_axis_states(
    first_state: AxisState,
    axis_state: &Res<State<AxisState>>,
    mut next_axis_state: Mut<NextState<AxisState>>,
    orientation_state: &Res<State<OrientationState>>,
    mut next_orientation_state: Mut<NextState<OrientationState>>,
    settings: &Res<BlenderTransformSettings>,
    
){
    if *axis_state.get() == first_state {
        if *orientation_state.get() == settings.default_orientation {
            if settings.default_orientation == OrientationState::Global {
                next_orientation_state.set(OrientationState::Local);
            } else {
                next_orientation_state.set(OrientationState::Global);
            }
        } else {
            next_axis_state.set(AxisState::Camera);
            next_orientation_state.set(settings.default_orientation);
        }

        
    } else {
        next_axis_state.set(first_state);
        next_orientation_state.set(settings.default_orientation);
    }
}


pub(crate) fn set_global_transform(
    target_entity: Entity,
    target_transform: Transform,
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
       TransformHelper,
    )>,
    parent_q: Query<&ChildOf>,
) {
    if let Ok(parent) = parent_q.get(target_entity) {
        
        let parent_gt = t_ps.p1().compute_global_transform(parent.0).unwrap_or_default();
        let parent_affine = parent_gt.affine().inverse();
        let new_affine = parent_affine * target_transform.compute_affine();
        let new_t = Transform::from_matrix(
            Mat4::from_mat3_translation(new_affine.matrix3.into(), new_affine.translation.into())
        );

        
        if let Ok((mut t, _)) = t_ps.p0().get_mut(target_entity) {
            *t = new_t;
        }
    } else {
        if let Ok((mut t, _)) = t_ps.p0().get_mut(target_entity) {
            *t = target_transform;
            
        }
    }
}

pub(crate) fn reset_selected(
    mut selected_entity: ResMut<SelectedEntity>,
    t_q: TransformHelper,
    transform_state: Res<State<BlenderTransformGizmoState>>,
    window: Single<&Window>,
    
) {

    if let Ok(t) = t_q.compute_global_transform(selected_entity.entity) {
        selected_entity.start_transform = t.compute_transform();
        selected_entity.accum_delta = match transform_state.get(){
            BlenderTransformGizmoState::Scale => Vec2::ONE, //so we don't multiply by 0 to start with..
            _ => Vec2::ZERO,
        };

        let Some(cursor_pos) = window.cursor_position() else {
            return;
        };

        selected_entity.start_vp = cursor_pos;
    }
    
}

pub(crate) fn reset_transform(
    mut selected_entity: ResMut<SelectedEntity>,
    t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
       TransformHelper,
    )>,
    parent_q: Query<&ChildOf>,
    
) {
    set_global_transform(
        selected_entity.entity,
        selected_entity.start_transform,
        t_ps,
        parent_q
    );
    selected_entity.start_vp = Vec2::ZERO;
    selected_entity.accum_delta = Vec2::ZERO;
}
