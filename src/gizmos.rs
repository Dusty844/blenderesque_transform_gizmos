use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::transform::{TransformSystems, helper::TransformHelper};
use bevy_mod_outline::{OutlinePlugin, OutlineVolume};

use crate::{BlenderTransformSettings, EditorCamera, SelectedEntity};
#[cfg(all(feature = "axis", feature = "orientation"))]
use crate::orientation::OrientationState;
#[cfg(feature = "axis")]
use crate::axis::AxisState;

pub struct BTGGizmoPlugin;

impl Plugin for BTGGizmoPlugin{
    fn build(&self, app: &mut App) {
        app.add_plugins(OutlinePlugin::JUMP_FLOOD);

        app.add_systems(Startup, dot.spawn());
        app.add_systems(Update, sync_selected_style);
        #[cfg(feature = "axis")]
        app.add_systems(Update, draw_gizmo_axes);
        app.add_systems(PostUpdate, draw_ui_dot.before(TransformSystems::Propagate)); 

        app.add_systems(Startup, set_gizmo_settings);

        app.init_gizmo_group::<AxesGizmos>();
        
    }
}


#[derive(Default, Reflect, GizmoConfigGroup)]
struct AxesGizmos;

#[derive(Component, Default, Clone, Copy)]
pub struct Dot;

fn dot() -> impl SceneList {
    bsn_list! {
        #Dot
        Mesh2d(asset_value(Circle::new(0.0))) // real radius comes from settings.selected_dot_size
        MeshMaterial2d<ColorMaterial>(asset_value(Color::WHITE))
        Dot
        Pickable::IGNORE
        Visibility::Hidden
        RenderLayers::layer(1)
        --
        Camera2d
        Pickable::IGNORE
        RenderLayers::layer(1)
        Camera {
            order: 100,
        }
    }
}

#[cfg(feature = "axis")]
fn draw_gizmo_axes(
    state: Res<State<AxisState>>,
    selected_entity: Res<SelectedEntity>,
    parent_q: Query<&ChildOf>,
    t_q: Query<&GlobalTransform>,
    mut gizmos: Gizmos<AxesGizmos>,
    #[cfg(feature = "orientation")]
    orientation_state: Res<State<OrientationState>>,
    #[cfg(feature = "orientation")]
    cam: Single<(&Camera, &GlobalTransform), With<EditorCamera>>,
    settings: Res<BlenderTransformSettings>,
){
    if selected_entity.entity == Entity::PLACEHOLDER {
        return;
    }
    let pos = selected_entity.start_transform.translation;

    let x_axis_color = settings.x_axis_color;
    let y_axis_color = settings.y_axis_color;
    let z_axis_color = settings.z_axis_color;

    let mut x_dir = Vec3::X;
    let mut y_dir = Vec3::Y;
    let mut z_dir = Vec3::Z;

    #[cfg(feature = "orientation")]
    match orientation_state.get() {
        OrientationState::Global => {}
        OrientationState::Local => {
            if let Ok(parent) = parent_q.get(selected_entity.entity) {
                if let Ok(p_t) = t_q.get(parent.0) {
                    x_dir = p_t.rotation() * x_dir;
                    y_dir = p_t.rotation() * y_dir;
                    z_dir = p_t.rotation() * z_dir;
                    
                }
            }
        }
        OrientationState::View => {
            x_dir = cam.1.rotation() * x_dir;
            y_dir = cam.1.rotation() * y_dir;
            z_dir = cam.1.rotation() * z_dir;

        }
    }
    #[cfg(not(feature = "orientation"))]
    if let Ok(parent) = parent_q.get(selected_entity.entity) {
        if let Ok(p_t) = t_q.get(parent.0) {
            x_dir = p_t.rotation() * x_dir;
            y_dir = p_t.rotation() * y_dir;
            z_dir = p_t.rotation() * z_dir;
                    
        }
    }

    match state.get() {
        AxisState::X => {
            gizmos.line(pos + x_dir * 1000.0, pos - x_dir * 1000.0,
                x_axis_color);
        },
        AxisState::Y => {
            gizmos.line(pos + y_dir * 1000.0, pos - y_dir * 1000.0,
                y_axis_color);
        },
        AxisState::Z => {
            gizmos.line(pos + z_dir * 1000.0, pos - z_dir * 1000.0,
                z_axis_color);
        },
        AxisState::PlaneYZ => {
            gizmos.line(pos + y_dir * 1000.0, pos - y_dir * 1000.0,
                y_axis_color);
            gizmos.line(pos + z_dir * 1000.0, pos - z_dir * 1000.0,
                z_axis_color);
        },
        AxisState::PlaneXZ => {
            gizmos.line(pos + x_dir * 1000.0, pos - x_dir * 1000.0,
                x_axis_color);
            gizmos.line(pos + z_dir * 1000.0, pos - z_dir * 1000.0,
                z_axis_color);
        },
        AxisState::PlaneXY => {
            gizmos.line(pos + x_dir * 1000.0, pos - x_dir * 1000.0,
                x_axis_color);
            gizmos.line(pos + y_dir * 1000.0, pos - y_dir * 1000.0,
                y_axis_color);
        },

        _ => {}
        
    }
    
}

fn set_gizmo_settings(
    mut config_store: ResMut<GizmoConfigStore>,
){
    config_store.config_mut::<AxesGizmos>().0.depth_bias = -1.;
}


fn draw_ui_dot(
    selected_entity: Res<SelectedEntity>,
    camera_s: Single<(&Camera, &GlobalTransform), With<EditorCamera>>,
    camera_2d: Single<(&Camera, &GlobalTransform), (With<Camera2d>, Without<EditorCamera>)>,
    mut t_ps: ParamSet<(Query<&mut Transform, With<Dot>>, TransformHelper)>,
){
    let Ok(t) = t_ps.p1().compute_global_transform(selected_entity.entity) else {return; };

    let Ok(vp) = camera_s.0.world_to_viewport(camera_s.1, t.translation()) else {return; };
    let Ok(world) = camera_2d.0.viewport_to_world_2d(camera_2d.1, vp) else {return; };

    if let Ok(mut dot) = t_ps.p0().single_mut() {
        dot.translation = world.extend(dot.translation.z);
    }
}

// keeps the selection highlight in sync when the colour or dot size is changed at runtime
fn sync_selected_style(
    settings: Res<BlenderTransformSettings>,
    selected_entity: Res<SelectedEntity>,
    mut outline_q: Query<&mut OutlineVolume>,
    dot_q: Query<(&Mesh2d, &MeshMaterial2d<ColorMaterial>), With<Dot>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last_dot_size: Local<f32>,
){
    if let Ok(mut outline) = outline_q.get_mut(selected_entity.entity) {
        if outline.colour != settings.selected_color {
            outline.colour = settings.selected_color;
        }
    }

    // the mesh has no readable radius, so the last applied size is remembered here
    let resize = *last_dot_size != settings.selected_dot_size;
    *last_dot_size = settings.selected_dot_size;

    for (mesh_h, material_h) in &dot_q {
        // get() first: get_mut() would dirty the whole material store every frame
        if materials.get(material_h.id()).is_some_and(|m| m.color != settings.selected_color) {
            if let Some(mut material) = materials.get_mut(material_h.id()) {
                material.color = settings.selected_color;
            }
        }

        if resize {
            if let Some(mut mesh) = meshes.get_mut(mesh_h.id()) {
                *mesh = Circle::new(settings.selected_dot_size).into();
            }
        }
    }
}
