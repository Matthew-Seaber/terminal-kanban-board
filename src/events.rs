use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_key_press(app: &mut App, key: KeyEvent) -> bool {
    if app.is_moving_task {
        match key.code {
            KeyCode::Char('m') => {
                app.is_moving_task = false;
            }

            KeyCode::Esc | KeyCode::Enter => app.is_moving_task = false,
            KeyCode::Left => app.move_task(-1),
            KeyCode::Right => app.move_task(1),
            _ => {}
        }

        return false;
    }

    if app.is_adding_task {
        match key.code {
            KeyCode::Esc => {
                app.is_adding_task = false;
            }

            KeyCode::Enter => {
                let title = app.input_buffer.trim().to_string();

                if !title.is_empty() {
                    app.add_task(title);
                    app.is_adding_task = false;
                }

                app.input_buffer.clear();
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

    if app.is_editing_task_name {
        match key.code {
            KeyCode::Esc => {
                app.is_editing_task_name = false;
            }

            KeyCode::Enter => {
                let new_title = app.input_buffer.trim().to_string();

                if !new_title.is_empty() {
                    app.edit_task_name(new_title);
                    app.is_editing_task_name = false;
                }

                app.input_buffer.clear();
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
            if app.selected_task_id.is_some() {
                app.is_editing_task_name = true;
            }
        }

        KeyCode::Char('d') => {
            app.delete_task();
        }

        KeyCode::Char('m') => {
            if app.selected_task_id.is_some() {
                app.is_moving_task = true;
            }
        }

        KeyCode::Up => {
            app.move_selection_vertical(-1);
        }

        KeyCode::Down => {
            app.move_selection_vertical(1);
        }

        KeyCode::Left => {
            app.move_selection_horizontal(-1);
        }

        KeyCode::Right => {
            app.move_selection_horizontal(1);
        }

        _ => {}
    }

    false
}
