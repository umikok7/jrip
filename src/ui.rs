use iced::{
    Border, Element, Length, Shadow,
    widget::{button, column, horizontal_rule, row, text},
};

use crate::app::{AppState, Message};

pub(crate) fn view(state: &AppState) -> Element<'_, Message> {
    let mkv_paths = state
        .current_files
        .iter()
        .filter(|file| !file.1)
        .map(|file| state.current_dir.join(&file.0))
        .collect::<Vec<_>>();

    let jrip_all_button = button(text("Jrip All").size(24)).on_press(Message::JRIPAll(mkv_paths));

    let mut content = column![
        row![
            text(state.current_dir.to_str().unwrap_or("unknow dir"))
                .size(32)
                .width(Length::Fill),
            jrip_all_button,
            button(text("Up").size(24)).on_press(Message::CD(
                state
                    .current_dir
                    .parent()
                    .unwrap_or(&state.current_dir)
                    .to_path_buf()
            )),
            button(text("exit").size(24)).on_press(Message::Exit)
        ]
        .spacing(8)
    ]
    .spacing(2)
    .padding(4);

    content = content.push(horizontal_rule(2));

    if let Some(pat) = &state.popup {
        content = content.push(row![
            text(pat).width(Length::Fill),
            button("close").on_press(Message::ClosePopup)
        ]);
        content = content.push(horizontal_rule(2));
    }

    for file in &state.current_files {
        let file_name = text(&file.0).size(18);
        let mut file_path = state.current_dir.clone();
        file_path.push(&file.0);

        if file.1 {
            content = content.push(
                button(file_name)
                    .style(dir_button_style())
                    .on_press(Message::CD(file_path)),
            );
        } else {
            content = content.push(row![
                file_name.width(Length::Fill),
                button(text("Jrip")).on_press(Message::JRIP(file_path))
            ]);
        }
    }

    content.into()
}

fn dir_button_style() -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    |_t, _e| button::Style {
        background: None,
        text_color: iced::Color::from_rgb(3.0 / 255.0, 161.0 / 255.0, 252.0 / 255.0),
        border: Border::default(),
        shadow: Shadow::default(),
    }
}
