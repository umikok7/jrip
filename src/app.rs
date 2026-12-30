use std::{path::PathBuf, process::Command};

use iced::{Task, window};

use crate::media::get_files;

#[derive(Debug)]
pub(crate) struct AppState {
    pub(crate) current_dir: PathBuf,
    pub(crate) current_files: Vec<(String, bool)>,
    pub(crate) popup: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        let current_dir = std::env::current_dir().unwrap();
        let current_files = get_files(&current_dir);
        Self {
            current_dir,
            current_files,
            popup: None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Exit,
    CD(PathBuf),
    JRIP(PathBuf),
    ClosePopup,
}

pub(crate) fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::Exit => window::get_latest().and_then(window::close),
        Message::CD(target) => {
            state.current_dir = target;
            state.current_files = get_files(&state.current_dir);
            Task::none()
        }
        Message::JRIP(path_buf) => {
            if let Some(parent) = path_buf.parent() {
                let mut new_file = parent.to_path_buf();
                new_file.push("output.mp3");

                if let Ok(outcome) = Command::new("ffmpeg")
                    .args([
                        "-i",
                        path_buf.to_str().unwrap_or("/home"),
                        "-y",
                        new_file.to_str().unwrap_or("/home"),
                    ])
                    .status()
                {
                    state.popup = Some(if outcome.success() {
                        String::from("vidio Jrip success!")
                    } else {
                        String::from("Error Jrip")
                    });
                }
            }
            Task::none()
        }
        Message::ClosePopup => {
            state.popup = None;
            Task::none()
        }
    }
}
