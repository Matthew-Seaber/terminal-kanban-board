use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_key_press(app: &mut App, key: KeyEvent) -> bool {
    if app.is_adding_task {
        match key.code {
            KeyCode::Esc => {
                app.is_adding_task = false;
            }

            KeyCode::Backspace => {
                app.input_buffer.pop();
            }

            KeyCode::Char(c) => {
                app.input_buffer.push(c);
            }

            _ => {}
        }

        return false;
    }

    match key.code {
        KeyCode::Esc => {
            return true;
        }

        KeyCode::Char('a') => {
            app.is_adding_task = true;
        }

        KeyCode::Char('e') => {
            app.is_editing_task = true;
        }

        KeyCode::Char('m') => {
            app.is_moving_task = true;
        }

        _ => {}
    } 
    
    false
}