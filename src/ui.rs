use ratatui::{Frame, layout::{Alignment, Constraint, Direction, Layout}, text::{Line, Span}, widgets::{Block, Borders, Paragraph}};

pub fn render(frame: &mut Frame) {
    let sections = Layout::default().direction(Direction::Vertical).constraints([
        Constraint::Length(3), // Header
        Constraint::Min(0), // Main board area
        Constraint::Length(3), // Footer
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
    ]).split(sections[1]);

    let todo = Block::default().title(" To Do ").borders(Borders::ALL);
    let in_progress = Block::default().title(" In Progress ").borders(Borders::ALL);
    let done = Block::default().title(" Done ").borders(Borders::ALL);

    frame.render_widget(todo, columns[0]);
    frame.render_widget(in_progress, columns[1]);
    frame.render_widget(done, columns[2]);

    let footer = Paragraph::new("[A] Add Task | [E] Edit Task | [D] Delete Task | [M] Move Task | [ESC] Quit").alignment(Alignment::Center);

    frame.render_widget(footer, sections[2]);
}