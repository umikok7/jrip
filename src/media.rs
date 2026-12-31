use std::{fs, path::PathBuf, process::Stdio, sync::Arc, time::Duration};

use tokio::{sync::Semaphore, task::JoinSet, time::timeout};

const MAX_CONCURRENT_JOBS: usize = 2;
const JOB_TIMEOUT: Duration = Duration::from_secs(30);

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

pub(crate) async fn jrip_all(paths: Vec<PathBuf>) -> (usize, usize) {
    let mut succeeded = 0;
    let mut failed = 0;

    // 最多 2 并发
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

    while let Some(result) = jobs.join_next().await {
        if matches!(result, Ok(true)) {
            succeeded += 1;
        } else {
            failed += 1;
        }
    }

    (succeeded, failed)
}
