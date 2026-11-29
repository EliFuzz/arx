use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadChunkOutcome {
    Continue,
    Stop,
}

pub fn file_read<P, F>(path: P, mut callback: F) -> Result<()>
where
    P: AsRef<Path>,
    F: FnMut(&[u8]) -> ReadChunkOutcome,
{
    let chunk_size = 1048576;
    let path = path.as_ref();
    let file = File::open(path).with_context(|| format!("io error opening {}", path.display()))?;
    let mut reader = BufReader::with_capacity(chunk_size, file);
    let mut buffer = vec![0u8; chunk_size];

    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .with_context(|| format!("io error reading {}", path.display()))?;

        if bytes_read == 0 {
            break;
        }

        match callback(&buffer[..bytes_read]) {
            ReadChunkOutcome::Continue => continue,
            ReadChunkOutcome::Stop => break,
        }
    }

    Ok(())
}
