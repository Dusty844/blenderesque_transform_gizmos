use bevy::{app::{App, Plugin, PostUpdate, Update}, ecs::{entity::{Entity, EntityHashMap}, hierarchy::ChildOf, message::{Message, MessageMutator, PopulatedMessageReader}, resource::Resource, system::{ParamSet, Query, ResMut}}, transform::{components::Transform, helper::TransformHelper}};

#[cfg(feature = "reflect")]
use bevy::{prelude::ReflectResource, reflect::Reflect};

use crate::{helper::set_global_transform};





pub(crate) struct BTGActionHistoryPlugin;

impl Plugin for BTGActionHistoryPlugin {
    fn build(&self, app: &mut App){
        app.insert_resource(ActionHistory::default());
        app.add_message::<Action>();
        app.add_message::<ReversionIntent>();

        app.add_systems(PostUpdate,collect_actions);
        app.add_systems(Update, undo_redo);
        
    }
}


#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Resource, Clone, Default)]
#[cfg_attr(feature = "reflect", reflect(Resource))]
pub struct ActionHistory{
    pub list: Vec<Action>,
    pub applied: EntityHashMap<usize>
}


#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, Message)]
pub struct Action{
    pub entity: Entity,
    pub start_transform: Transform,
    pub end_transform: Transform,
}

#[cfg_attr(feature = "reflect", derive(Reflect))]
#[derive(Clone, Copy, Message)]
pub struct ReversionIntent{
    pub redo: bool,
    pub entity: Option<Entity>,
}


fn undo_redo(
    mut t_ps: ParamSet<(
        Query<(&mut Transform, Option<&ChildOf>)>,
       TransformHelper,
    )>,
    parent_q: Query<&ChildOf>,
    mut reverse: PopulatedMessageReader<ReversionIntent>,
    mut history: ResMut<ActionHistory>,
) {

    if !reverse.is_empty() {
        let history = &mut *history;

        for rev_rq in reverse.read() {
            let Some(target) = rev_rq.entity.or_else(||
                find_global_target(history, rev_rq.redo)) else {
                continue;
            };

            let applied = history.applied.get(&target).copied().unwrap_or(0);
            let mut target_list = history.list.iter().filter(
                |a| a.entity == target 
            );

            let new_transform = if rev_rq.redo {
                let Some(action) = target_list.nth(applied) else {continue;};
                let t = action.end_transform;
                history.applied.insert(target, applied + 1);
                t
            } else {
                if applied == 0 {
                    continue;
                }
                let Some(action) = target_list.nth(applied - 1) else {continue;};
                let t = action.start_transform;
                history.applied.insert(target, applied - 1);
                t
            };
            set_global_transform(target, new_transform,&mut t_ps, parent_q);
            
        }
        
    }

    



    

    

    
    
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

// finds either the least recent action not applied (in case of redo) or
// the most recent applied action (in the case of an undo)
fn find_global_target(history: &ActionHistory, redo: bool) -> Option<Entity> {
    let mut seen: EntityHashMap<usize> = EntityHashMap::default();
    let mut latest_applied = None;

    for a in &history.list {
        // index of current entity action 
        let idx = seen.entry(a.entity).or_insert(0);
        let applied = history.applied.get(&a.entity).copied().unwrap_or(0);

        // current index less then most recent action for this entity?
        let is_applied = *idx < applied;

        //increase the seen index of this entity
        *idx += 1;

        if redo {
            if !is_applied{
                //since we count from zero, in the case of a redo, the
                // first thing that comes back will be the first action
                // after the current applied one, makes this the next
                // thing to redo.
                return Some(a.entity);
            }
        } else if is_applied {
            
            latest_applied = Some(a.entity)
        }
    }
    // just return the entity of the most recent past action if
    // everything is already up to date (and not redoing)
    latest_applied
}

