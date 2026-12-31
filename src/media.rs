use std::{fs, path::PathBuf, process::Stdio, sync::Arc, time::Duration};

use tokio::{
    sync::{Semaphore, mpsc},
    task::JoinSet,
    time::timeout,
};
use tokio_stream::{Stream, wrappers::ReceiverStream};

const MAX_CONCURRENT_JOBS: usize = 2;
const JOB_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy)]
pub(crate) struct JripAllProgress {
    pub(crate) completed: usize,
    pub(crate) total: usize,
    pub(crate) succeeded: usize,
    pub(crate) failed: usize,
}

pub(crate) fn get_files(path: &PathBuf) -> Vec<(String, bool)> {
    let mut dirs = Vec::default();
    let mut files = Vec::default();

    if let Ok(read_dir) = fs::read_dir(path) {
        for read in read_dir {
            if let Ok(dir_entry) = read {
                if let Some(name) = dir_entry.file_name().to_str() {
                    if dir_entry.path().is_dir() {
                        dirs.push((name.to_string(), true));
                    } else if name.ends_with("mkv") {
                        files.push((name.to_string(), false));
                    }
                }
            }
        }
    }

    dirs.append(&mut files);
    dirs
}

pub(crate) async fn jrip(path_buf: PathBuf) -> bool {
    let Some(parent) = path_buf.parent() else {
        return false;
    };
    let new_file = parent.join("output.mp3");

    let Ok(mut child) = tokio::process::Command::new("ffmpeg")
        .arg("-i")
        .arg(path_buf)
        .arg("-y")
        .arg(new_file)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    else {
        return false;
    };

    matches!(
        timeout(JOB_TIMEOUT, child.wait()).await,
        Ok(Ok(status)) if status.success()
    )
}

// jrip_all 一个用 Semaphore 控制并发度的任务池，也可以理解为一种有界并发任务扇出。
pub(crate) fn jrip_all(paths: Vec<PathBuf>) -> impl Stream<Item = JripAllProgress> {
    let total = paths.len();
    let (tx, rx) = mpsc::channel(16);

    tokio::spawn(async move {
        let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_JOBS));
        let mut jobs = JoinSet::new();

        for path in paths {
            let semaphore = semaphore.clone();
            jobs.spawn(async move {
                let Ok(_permit) = semaphore.acquire_owned().await else {
                    return false;
                };
                jrip(path).await
            });
        }

        let mut succeeded = 0;
        let mut failed = 0;
        let mut completed = 0;

        while let Some(result) = jobs.join_next().await {
            completed += 1;

            if matches!(result, Ok(true)) {
                succeeded += 1;
            } else {
                failed += 1;
            }

            let progress = JripAllProgress {
                completed,
                total,
                succeeded,
                failed,
            };

            if tx.send(progress).await.is_err() {
                jobs.abort_all();
                break;
            }
        }
    });

    ReceiverStream::new(rx)
}
