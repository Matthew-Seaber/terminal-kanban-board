use crate::app::App;
use crate::task::Status;

use ratatui::{Frame, layout::{Alignment, Constraint, Direction, Layout}, style::{Modifier, Style}, text::{Line, Span}, widgets::{Block, Borders, Paragraph}};

fn get_tasks_by_status(app: &App, status: Status) -> Vec<Line<'static>> {
    app.tasks.iter().filter(|task| task.status == status).map(
        |task| {
            let selected = Some(task.id) == app.selected_task_id;

            if selected {
                Line::from(format!("> {}", task.title))
            } else {
                Line::from(format!("  {}", task.title))
            }
        }
    ).collect()
}

pub fn render(frame: &mut Frame, app: &App) {
    let sections = Layout::default().direction(Direction::Vertical).constraints([
        Constraint::Length(2), // Header
        Constraint::Length(1), // Blank line
        Constraint::Min(0), // Main board area
        Constraint::Length(1), // Blank line
        Constraint::Length(3), // User input area
        Constraint::Length(2), // Footer
    ]).split(frame.area());

    let header = Paragraph::new(vec![
        Line::from(Span::raw("Kanban Board")),
        Line::from(Span::raw("Track your tasks and get work done!")),
    ]).alignment(Alignment::Center);

    frame.render_widget(header, sections[0]);

    let columns = Layout::default().direction(Direction::Horizontal).constraints([
        Constraint::Percentage(33),
        Constraint::Percentage(34),
        Constraint::Percentage(33),
    ]).split(sections[2]);

    let todo = Paragraph::new(get_tasks_by_status(app, Status::ToDo)).block(Block::default().title(" To Do ").borders(Borders::ALL));
    let in_progress = Paragraph::new(get_tasks_by_status(app, Status::InProgress)).block(Block::default().title(" In Progress ").borders(Borders::ALL));
    let done = Paragraph::new(get_tasks_by_status(app, Status::Done)).block(Block::default().title(" Done ").borders(Borders::ALL));

    frame.render_widget(todo, columns[0]);
    frame.render_widget(in_progress, columns[1]);
    frame.render_widget(done, columns[2]);

    let input_area = Paragraph::new(app.input_buffer.as_str()).block(Block::default().title(" Input ").borders(Borders::ALL));

    frame.render_widget(input_area, sections[4]);

    let add_style = if app.is_adding_task {
        Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        Style::default()
    };

    let edit_style = if app.is_editing_task_name {
        Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        Style::default()
    };

    let move_style = if app.is_moving_task {
        Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        Style::default()
    };

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[A] Add Task", add_style),
        Span::raw(" | "),
        Span::styled("[E] Edit Task Name", edit_style),
        Span::raw(" | [D] Delete Task | "),
        Span::styled("[M] Move Task", move_style),
        Span::raw(if app.is_adding_task || app.is_editing_task_name || app.is_moving_task {
            " | [ENTER] Done"
        } else {
            ""
        }),
        Span::raw(" | [ESC] "),
        Span::raw(if app.is_adding_task || app.is_editing_task_name || app.is_moving_task {
            "Cancel"
        } else {
            "Quit"
        }),
    ])).alignment(Alignment::Center);

    frame.render_widget(footer, sections[5]);
}