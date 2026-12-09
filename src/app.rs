use crate::{events, ui};
use crate::task::{Task, Status};

use ratatui::DefaultTerminal;
use crossterm::event::{self, Event, KeyEventKind};

pub struct App {
    pub tasks: Vec<Task>,
    pub selected_task_id: Option<u16>,
    pub input_buffer: String,
    pub is_adding_task: bool,
    pub is_editing_task: bool,
    pub is_moving_task: bool,
    next_task_id: u16,
}

impl App {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            selected_task_id: None,
            input_buffer: String::new(),
            is_adding_task: false,
            is_editing_task: false,
            is_moving_task: false,
            next_task_id: 1,
        }
    }
}

pub fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();

    loop {
        terminal.draw(ui::render)?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if events::handle_key_press(&mut app, key) {
                    break;
                }
            }
        }
    }

    Ok(())
}