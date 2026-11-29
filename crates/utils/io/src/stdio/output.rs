use std::io::{Write, stderr, stdout};
use std::sync::mpsc::{Sender, channel};
use std::thread::{JoinHandle, spawn};

enum Channel {
    Out,
    Err,
}

struct Message {
    channel: Channel,
    bytes: Vec<u8>,
}

pub struct OutputStreamer {
    tx: Sender<Message>,
    thread: JoinHandle<()>,
}

#[derive(Clone)]
pub struct OutputHandle {
    tx: Sender<Message>,
}

impl OutputStreamer {
    pub fn spawn() -> Self {
        let (tx, rx) = channel::<Message>();
        let thread = spawn(move || {
            let stdout = stdout();
            let stderr = stderr();
            let mut out = stdout.lock();
            let mut err = stderr.lock();
            while let Ok(message) = rx.recv() {
                match message.channel {
                    Channel::Out => {
                        let _ = out.write_all(&message.bytes);
                        let _ = out.flush();
                    }
                    Channel::Err => {
                        let _ = err.write_all(&message.bytes);
                        let _ = err.flush();
                    }
                }
            }
            let _ = out.flush();
            let _ = err.flush();
        });
        Self { tx, thread }
    }

    pub fn handle(&self) -> OutputHandle {
        OutputHandle { tx: self.tx.clone() }
    }

    pub fn shutdown(self) {
        let Self { tx, thread } = self;
        drop(tx);
        let _ = thread.join();
    }
}

impl OutputHandle {
    pub fn out_line(&self, line: impl AsRef<str>) {
        let _ = self.tx.send(line_message(Channel::Out, line.as_ref()));
    }

    pub fn err_line(&self, line: impl AsRef<str>) {
        let _ = self.tx.send(line_message(Channel::Err, line.as_ref()));
    }
}

fn line_message(channel: Channel, line: &str) -> Message {
    let source = line.as_bytes();
    let mut bytes = Vec::with_capacity(source.len() + 1);
    bytes.extend_from_slice(source);
    bytes.push(b'\n');
    Message { channel, bytes }
}
