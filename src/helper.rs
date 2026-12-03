#[cfg(any(
    feature = "action_history",
    feature = "axis",
    feature = "orientation",
    feature = "translation",
    feature = "rotation",
    feature = "scale",
    feature = "trackball"
))]
use bevy::prelude::*;

#[cfg(any(
    feature = "axis",
    feature = "orientation",
    feature = "translation",
    feature = "rotation",
    feature = "scale",
    feature = "trackball"
))]
use crate::{BlenderTransformGizmoState, SelectedEntity};


#[cfg(all(feature = "axis", any(feature = "translation", feature = "rotation")))]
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

#[cfg(any(
    feature = "action_history",
    feature = "axis",
    feature = "orientation",
    feature = "translation",
    feature = "rotation",
    feature = "scale",
    feature = "trackball"
))]
pub(crate) fn set_global_transform(
    target_entity: Entity,
    target_transform: Transform,
    t_ps: &mut ParamSet<(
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

#[cfg(any(
    feature = "translation",
    feature = "rotation",
    feature = "scale",
    feature = "trackball"
))]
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

#[cfg(any(
    feature = "axis",
    feature = "orientation",
    feature = "translation",
    feature = "rotation",
    feature = "scale",
    feature = "trackball"
))]
pub(crate) fn reset_transform(
    mut selected_entity: ResMut<SelectedEntity>,
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
       TransformHelper,
    )>,
    parent_q: Query<&ChildOf>,
    transform_state: Res<State<BlenderTransformGizmoState>>,
) {
    set_global_transform(
        selected_entity.entity,
        selected_entity.start_transform,
        &mut t_ps,
        parent_q
    );
    selected_entity.start_vp = Vec2::ZERO;
    selected_entity.accum_delta = match transform_state.get() {
        BlenderTransformGizmoState::Scale => Vec2::ONE,
        _ => Vec2::ZERO,
    };
}

#[cfg(feature = "rotation")]
pub(crate) fn rotation_snap(v: &mut f32, step: f32, held: bool) {
    if held && step != 0.0 {
        *v = (*v / step).round() * step;
    }
}

#[cfg(feature = "trackball")]
pub(crate) fn trackball_snap(v: &mut Vec2, step: f32, held: bool) {
    if held && step != 0.0 {
        *v = (*v / step).round() * step;
    }
} 
