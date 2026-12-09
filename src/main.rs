mod app;
mod ui;
mod events;
mod task;

fn main() -> std::io::Result<()> {
    ratatui::run(app::run)
}
