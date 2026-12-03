use bevy::{input::{ButtonState, keyboard::{Key, KeyboardInput}}, prelude::*};
use crate::{BlenderTransformGizmoState, axis::AxisState};
use mexe::eval;

pub struct BTGNumericInputPlugin;

impl Plugin for BTGNumericInputPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(NumericInput::default());
        app.add_systems(Update, numeric_input);

    }
}


#[cfg_attr(feature = "reflect", derive(Reflect))]
#[cfg_attr(feature = "reflect", reflect(Resource))]
#[derive(Clone, Default, Resource)]
pub struct NumericInput{
    pub input: String,
    pub active: bool,
    pub delta: Option<f32>,
}

fn is_allowed(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | '*' | '/' | '(' | ')' | ' ' )
}

fn numeric_input(
    mut input: MessageReader<KeyboardInput>,
    mut buf: ResMut<NumericInput>,
    axis_state: Res<State<AxisState>>,
    main_state: Res<State<BlenderTransformGizmoState>>
) {
    
    for ev in input.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        match ev.logical_key {
            Key::Backspace => {
                buf.input.pop();
                if is_complete(&buf.input) {
                    if let Ok(value) = eval(normalize(&buf.input)) {
                        buf.delta = Some(value.val_num_f32());
                    }                            
                }
                if buf.input.is_empty(){
                    buf.active = false;
                }
                
            }
            _ => {
                if let Some(text) = &ev.text {
                    let axis = *axis_state.get();
                    let allowed = axis == AxisState::X || axis == AxisState::Y || axis == AxisState::Z;
                    let scale = *main_state.get() == BlenderTransformGizmoState::Scale &&
                        axis == AxisState::Camera;
                    
                    if text.contains(|c| is_allowed(c)) && (allowed || scale)
                    {
                        buf.active = true;
                        if buf.input.is_empty() {
                            buf.delta = None;
                        }
                        buf.input.extend(text.chars().filter(|c| is_allowed(*c)));
                        if is_complete(&buf.input) {
                            if let Ok(value) = eval(normalize(&buf.input)) {
                                buf.delta = Some(value.val_num_f32());
                            }                            
                        }
                    } 


                }
            }
        }
    }
        
}


//makes sure .2 or -.2 or 1+.2 become 0.2, -0.2 etc.
fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 1);
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if c == '.' && !prev.is_some_and(|p| p.is_ascii_digit()) {
            out.push('0');
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

fn is_complete(s: &str) -> bool {
    !matches!(
        s.trim_end().chars().last(),
        None | Some('.' | '+' | '-' | '*' | '/' | '^' | '(')
    )
}

