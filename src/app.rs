use crossterm::event::{self, Event, KeyEventKind};
use ratatui::DefaultTerminal;
use jiff::{Timestamp, ToSpan};

use crate::task::{Status, Task};
use crate::{events, ui, storage};

pub struct App {
    pub tasks: Vec<Task>,
    pub selected_task_id: Option<u16>,
    pub input_buffer: String,
    pub is_adding_task: bool,
    pub is_editing_task_name: bool,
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
            is_editing_task_name: false,
            is_moving_task: false,
            next_task_id: 1,
        }
    }

    pub fn save_tasks(&self) {
        storage::save_tasks(&self.tasks);
    }

    pub fn add_task(&mut self, title: String) {
        let Some(new_status) = self.selected_task_id.and_then(|id| {
            self.tasks.iter().find(|task| task.id == id).map(|task| task.status)
        }).or(Some(Status::ToDo)) else {
            return;
        };

        let new_task = Task {
            id: self.next_task_id,
            title: title,
            status: new_status,
            same_status_since: Timestamp::now(),
        };

        self.selected_task_id = Some(new_task.id);
        self.tasks.push(new_task);
        self.next_task_id += 1;

        self.save_tasks();
    }

    pub fn edit_task_name(&mut self, new_title: String) {
        if let Some(id) = self.selected_task_id {
            for task in &mut self.tasks {
                if task.id == id {
                    task.title = new_title;
                    break;
                }
            }
        }

        self.save_tasks();
    }

    pub fn delete_task(&mut self) {
        if let Some(id) = self.selected_task_id {
            self.tasks.retain(|task| task.id != id);
            self.selected_task_id = None;
        }

        self.save_tasks();
    }

    pub fn move_task(&mut self, direction: i8) {
        let Some(id) = self.selected_task_id else {
            return;
        };
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return;
        };

        task.status = match (task.status, direction) {
            (Status::ToDo, 1) => Status::InProgress,
            (Status::InProgress, -1) => Status::ToDo,
            (Status::InProgress, 1) => Status::Done,
            (Status::Done, -1) => Status::InProgress,
            (status, _) => status,
        };

        self.save_tasks();
    }

    pub fn move_selection_vertical(&mut self, amount: i16) {
        let Some(current_id) = self.selected_task_id else {
            self.selected_task_id = self.tasks.first().map(|task| task.id);

            return;
        };

        let Some(current_task) = self.tasks.iter().find(|task| task.id == current_id) else {
            self.selected_task_id = None;

            return;
        };

        let status = current_task.status;

        let current_status_task_ids: Vec<u16> = self
            .tasks
            .iter()
            .filter(|task| task.status == status)
            .map(|task| task.id)
            .collect();

        let Some(index) = current_status_task_ids.iter().position(|id| *id == current_id) else {
            return;
        };

        let next_index = if amount < 0 {
            index.saturating_sub(amount.unsigned_abs() as usize)
        } else {
            index.saturating_add(amount as usize).min(current_status_task_ids.len() - 1)
        };

        self.selected_task_id = Some(current_status_task_ids[next_index]);
    }

    pub fn move_selection_horizontal(&mut self, amount: i16) {
        let Some(current_id) = self.selected_task_id else {
            self.selected_task_id = if amount < 0 {
                self.tasks.last().map(|task| task.id)
            } else {
                self.tasks.first().map(|task| task.id)
            };

            return;
        };

        let Some(current_task) = self.tasks.iter().find(|task| task.id == current_id) else {
            self.selected_task_id = None;

            return;
        };

        let current_status = current_task.status;
        let current_row = self
            .tasks
            .iter()
            .filter(|task| task.status == current_status)
            .position(|task| task.id == current_id)
            .unwrap_or(0);

        let direction = amount.signum();
        let statuses = [Status::ToDo, Status::InProgress, Status::Done];
        
        let Some(current_column) = statuses.iter().position(|status| *status == current_status) else {
            return;
        };

        let next_status = if direction > 0 {
            statuses
                .iter()
                .skip(current_column + 1)
                .find(|status| self.tasks.iter().any(|task| task.status == **status))
        } else if direction < 0 {
            statuses[..current_column]
                .iter()
                .rev()
                .find(|status| self.tasks.iter().any(|task| task.status == **status))
        } else {
            None
        };

        let Some(next_status) = next_status.copied() else {
            return;
        };

        let task_ids: Vec<u16> = self
            .tasks
            .iter()
            .filter(|task| task.status == next_status)
            .map(|task| task.id)
            .collect();
        
        if !task_ids.is_empty() {
            self.selected_task_id = Some(task_ids[current_row.min(task_ids.len() - 1)]);
        }
    }
}

pub fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();

    for task in storage::get_tasks() {
        app.next_task_id = app.next_task_id.max(task.id + 1);
        app.tasks.push(task);
    }

    let expired_task_ids: Vec<u16> = app
        .tasks
        .iter()
        .filter(|task| task.same_status_since < Timestamp::now() - 72.hours() && task.status == Status::Done)
        .map(|task| task.id)
        .collect();

    for id in expired_task_ids {
        app.selected_task_id = Some(id);
        app.delete_task();
    }

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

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
