mod app;
mod ui;
mod events;
mod task;
mod storage;

fn main() -> std::io::Result<()> {
    ratatui::run(app::run)
}
