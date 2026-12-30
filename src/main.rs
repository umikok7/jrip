mod app;
mod media;
mod ui;

fn main() -> iced::Result {
    iced::application("Jrip", app::update, ui::view)
        .theme(|_state| iced::Theme::KanagawaDragon)
        .run()
}
