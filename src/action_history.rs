use bevy::{app::{App, Plugin, PostUpdate, Update}, ecs::{entity::{Entity, EntityHashMap}, hierarchy::ChildOf, message::{Message, MessageMutator}, resource::Resource, system::{ParamSet, Query, Res, ResMut}}, input::{ButtonInput, keyboard::KeyCode}, prelude::ReflectResource, reflect::Reflect, transform::{components::Transform, helper::TransformHelper}};

use crate::{BlenderTransformKeybinds, SelectedEntity, helper::set_global_transform};





pub(crate) struct BTGActionHistoryPlugin;

impl Plugin for BTGActionHistoryPlugin {
    fn build(&self, app: &mut App){
        app.insert_resource(ActionHistory::default());
        app.add_message::<Action>();

        app.add_systems(PostUpdate,collect_actions);
        app.add_systems(Update, undo_redo);
        
    }
}


#[derive(Resource, Clone, Default, Reflect)]
#[reflect(Resource)]
pub struct ActionHistory{
    pub list: Vec<Action>,
    pub applied: EntityHashMap<usize>
}


#[derive(Clone, Copy, Reflect, Message)]
pub struct Action{
    pub entity: Entity,
    pub start_transform: Transform,
    pub end_transform: Transform,
}


// fn undo_redo(
//     selected_entity: Res<SelectedEntity>,
//     t_ps: ParamSet<(
//         Query<(&mut Transform, Option<&ChildOf>)>,
//        TransformHelper,
//     )>,
//     parent_q: Query<&ChildOf>,
//     keyboard_input: Res<ButtonInput<KeyCode>>,
//     keybinds: Res<BlenderTransformKeybinds>,
//     mut history: ResMut<ActionHistory>,
// ) {

//     let main_mod = keyboard_input.pressed(keybinds.modifier);
//     let second_mod = keyboard_input.pressed(keybinds.redo_modifier);
//     let main_key = keyboard_input.just_pressed(keybinds.undo_redo);


//     if main_mod && main_key && !second_mod {

//         let target_entity = selected_entity.entity;

//         if target_entity == Entity::PLACEHOLDER {
//             return;
//         }

//         let Some(most_recent) =
//             history.current.get(&target_entity)
//         else {return; };

//         //find most recent action
//         let Some(most_recent_action) =
//             history.list.iter().enumerate().filter(
//                 |x| x.1.entity == target_entity && x.0 <= *most_recent 
//             ).last() else {return; };


//         let new_transform = most_recent_action.1.start_transform;
//         let new_list_index = most_recent_action.0;

//         if new_list_index == 0 {
//             history.current.remove(&target_entity);
            
//         }else {
//             history.current.insert(target_entity, new_list_index - 1);
            
//         }
//         //set the new current for this entity.

//         set_global_transform(
//             selected_entity.entity,
//             new_transform,
//             t_ps,
//             parent_q
//         );
//     } else if main_mod && main_key && second_mod {

//         let target_entity = selected_entity.entity;

//         if target_entity == Entity::PLACEHOLDER {
//             return;
//         }

//         let Some(most_recent) =
//             history.current.get(&target_entity)
//         else {return; };

//         //find most recent action
//         let Some(most_recent_action) =
//             history.list.iter().enumerate().filter(
//                 |x| x.1.entity == target_entity && x.0 >= *most_recent 
//             ).nth(0) else {return; };

        
//         let new_transform = most_recent_action.1.start_transform;
//         let new_list_index = most_recent_action.0;

//         history.current.insert(target_entity, new_list_index + 1);
            
//         //set the new current for this entity.

//         set_global_transform(
//             selected_entity.entity,
//             new_transform,
//             t_ps,
//             parent_q
//         );
//     }

    
    
// }

fn undo_redo(
    selected_entity: Res<SelectedEntity>,
    t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
       TransformHelper,
    )>,
    parent_q: Query<&ChildOf>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    keybinds: Res<BlenderTransformKeybinds>,
    mut history: ResMut<ActionHistory>,
) {

    let main_mod = keyboard_input.pressed(keybinds.modifier);
    let second_mod = keyboard_input.pressed(keybinds.redo_modifier);
    let main_key = keyboard_input.just_pressed(keybinds.undo_redo);


    if !(main_mod && main_key) {
        return;
    }

    let target = selected_entity.entity;
    if target == Entity::PLACEHOLDER {
        return;
    }

    let history = &mut *history;
    let applied = history.applied.get(&target).copied().unwrap_or(0);

    let mut target_list = history.list.iter().filter(
        |a| a.entity == target
    );

    let new_transform = if !second_mod {
        if applied == 0 {
            return;
        }
        let Some(action) = target_list.nth(applied - 1) else {return; };
        let t = action.start_transform;
        history.applied.insert(target, applied - 1);
        t
    } else {
        let Some(action) = target_list.nth(applied) else {return; };
        let t = action.end_transform;
        history.applied.insert(target, applied + 1);
        t
    };

    set_global_transform(target, new_transform, t_ps, parent_q);
    
}

fn collect_actions(
    mut history: ResMut<ActionHistory>,
    mut actions: MessageMutator<Action>,
) {
    for action in actions.read() {
        push_item(&mut *history, *action);
    }
}


fn push_item(history: &mut ActionHistory, action: Action) {
    let applied = history.applied.get(&action.entity).copied().unwrap_or(0);

    let mut seen = 0;
    history.list.retain(|a| {
        if a.entity != action.entity {
            return true;
        }
        let keep = seen < applied;
        seen += 1;
        keep
    });

    history.list.push(action);
    history.applied.insert(action.entity, applied + 1);
}


