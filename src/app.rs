use std::path::PathBuf;

use iced::{Task, window};

use crate::media::{JripAllProgress, get_files, jrip_all};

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
    JRIPFinished(bool),
    JRIPAll(Vec<PathBuf>),
    JRIPAllProgress(JripAllProgress),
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
            Task::perform(crate::media::jrip(path_buf), Message::JRIPFinished)
        }
        Message::JRIPFinished(success) => {
            state.popup = Some(if success {
                String::from("vidio Jrip success!")
            } else {
                String::from("Error Jrip")
            });
            Task::none()
        }
        Message::JRIPAll(paths) => {
            if paths.is_empty() {
                state.popup = Some(String::from("No mkv files to Jrip"));
                Task::none()
            } else {
                state.popup = Some(format!("Jrip all started: 0/{}", paths.len()));
                Task::run(jrip_all(paths), Message::JRIPAllProgress)
            }
        }
        Message::JRIPAllProgress(progress) => {
            state.popup = Some(if progress.completed == progress.total {
                format!(
                    "Jrip all finished: {} succeeded, {} failed",
                    progress.succeeded, progress.failed
                )
            } else {
                format!(
                    "Jrip all: {}/{} done ({} succeeded, {} failed)",
                    progress.completed, progress.total, progress.succeeded, progress.failed
                )
            });
            Task::none()
        }
        Message::ClosePopup => {
            state.popup = None;
            Task::none()
        }
    }
}
