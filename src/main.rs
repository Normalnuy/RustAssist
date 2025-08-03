mod app;
mod ai;
mod commands;

fn main() {
    let mut app = app::Application::new();
    app.run();
}