use iced::{
    Element, Task,
    widget::{button, text, column},
};

#[derive(Debug, Default)]
struct AppState {}

#[derive(Debug, Clone)]
enum Message {
    Exit,
}

fn update(_state: &mut AppState, _message: Message) -> Task<Message> {
    Task::none()
}

fn view(_state: &AppState) -> Element<'_, Message> {
    column![
        text("hello from application").size(24),
        button(text("exit").size(24)).on_press(Message::Exit)
    ]
    .into()
}

fn main() -> iced::Result {
    iced::application("Jrip", update,view)
    .theme(|_s| iced::Theme::KanagawaDragon)
    .run()
}

