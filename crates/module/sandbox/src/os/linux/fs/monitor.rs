use libc::{
    IN_CLOEXEC, IN_CREATE, IN_DELETE_SELF, IN_MOVE_SELF, IN_MOVED_TO, IN_NONBLOCK, POLLIN,
    inotify_add_watch, inotify_init1, poll, pollfd, read,
};
use std::{
    ffi::CString,
    fs::{remove_dir_all, remove_file, symlink_metadata},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::ffi::OsStrExt,
    },
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread::{JoinHandle, sleep, spawn},
    time::Duration,
};

pub(in crate::os::linux::fs) struct ProtectedCreateMonitor {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<bool>,
}

impl ProtectedCreateMonitor {
    pub(in crate::os::linux::fs) fn start(targets: &[PathBuf]) -> Option<Self> {
        (!targets.is_empty()).then(|| {
            let stop = Arc::new(AtomicBool::new(false));
            let monitor_stop = Arc::clone(&stop);
            let targets = targets.to_vec().into_boxed_slice();

            let handle = spawn(move || {
                let raw_fd = unsafe { inotify_init1(IN_NONBLOCK | IN_CLOEXEC) };

                let watcher =
                    (raw_fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(raw_fd) }).filter(|fd| {
                        targets
                            .iter()
                            .filter_map(|target| {
                                CString::new(target.parent()?.as_os_str().as_bytes()).ok()
                            })
                            .fold(false, |watched, parent| {
                                watched
                                    | unsafe {
                                        inotify_add_watch(
                                            fd.as_raw_fd(),
                                            parent.as_ptr(),
                                            IN_CREATE | IN_MOVED_TO | IN_DELETE_SELF | IN_MOVE_SELF,
                                        ) >= 0
                                    }
                            })
                    });

                let mut violated = false;

                loop {
                    violated |= targets.iter().fold(false, |found, target| {
                        let Ok(meta) = symlink_metadata(target) else {
                            return found;
                        };

                        let _ = if meta.is_dir() {
                            remove_dir_all(target)
                        } else {
                            remove_file(target)
                        };

                        true
                    });

                    if monitor_stop.load(Relaxed) {
                        return violated;
                    }

                    if let Some(fd) = &watcher {
                        let mut poll_fd = pollfd { fd: fd.as_raw_fd(), events: POLLIN, revents: 0 };

                        if unsafe { poll(&mut poll_fd, 1, 10) } > 0 {
                            let mut buf = [0; 4096];
                            while unsafe {
                                read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len())
                            } > 0
                            {}
                        }
                    } else {
                        sleep(Duration::from_millis(1));
                    }
                }
            });

            Self { stop, handle }
        })
    }

    pub(in crate::os::linux::fs) fn stop(self) -> bool {
        self.stop.store(true, Relaxed);
        self.handle.join().unwrap_or(false)
    }
}
