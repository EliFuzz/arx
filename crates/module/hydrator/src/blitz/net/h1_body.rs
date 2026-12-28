use crate::blitz::net::ResponseLimit;
use anyhow::{Result, anyhow, ensure};
use std::str::from_utf8;
use tokio::io::AsyncReadExt;

const MAX_CHUNK_SIZE_LINE_BYTES: usize = 4096;

pub(in crate::blitz) async fn read_body<S>(
    stream: &mut S,
    initial: &[u8],
    content_length: Option<usize>,
    limit: ResponseLimit,
) -> Result<Vec<u8>>
where
    S: AsyncReadExt + Unpin,
{
    let expected = content_length.unwrap_or(usize::MAX);
    let mut body = initial[..expected.min(initial.len())].to_vec();
    let mut unread = ((expected - body.len()) as u64)
        .min(limit.body_bytes.saturating_add(1).saturating_sub(body.len() as u64));
    let mut chunk = [0u8; 8192];
    while unread > 0 {
        let window = &mut chunk[..usize::try_from(unread).unwrap_or(usize::MAX).min(8192)];
        let read =
            limit.timed_read(stream.read(window)).await?.map_err(|e| anyhow!("h1 body: {e}"))?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..read]);
        unread -= read as u64;
    }
    limit.ensure_body(body.len() as u64)?;
    ensure!(content_length.is_none_or(|length| body.len() >= length), "h1: unexpected EOF in body");
    Ok(body)
}

pub(in crate::blitz) async fn read_chunked<S>(
    stream: &mut S,
    initial: &[u8],
    limit: ResponseLimit,
) -> Result<Vec<u8>>
where
    S: AsyncReadExt + Unpin,
{
    let mut raw = Vec::from(initial);
    let mut decoded = Vec::new();
    let mut cursor = 0;
    let mut tmp = [0u8; 8192];
    loop {
        let line_end = loop {
            if let Some(rel) = raw[cursor..].windows(2).position(|w| w == b"\r\n") {
                ensure!(rel <= MAX_CHUNK_SIZE_LINE_BYTES, "h1: chunk size line too long");
                break cursor + rel;
            }
            ensure!(
                raw.len() - cursor <= MAX_CHUNK_SIZE_LINE_BYTES,
                "h1: chunk size line too long"
            );
            let n = limit
                .timed_read(stream.read(&mut tmp[..4096]))
                .await?
                .map_err(|e| anyhow!("h1 chunk: {e}"))?;
            ensure!(n != 0, "h1: unexpected EOF in chunked body");
            raw.extend_from_slice(&tmp[..n]);
        };
        let size_str =
            from_utf8(&raw[cursor..line_end]).map_err(|e| anyhow!("h1 chunk size: {e}"))?;
        let size_str = size_str.split(';').next().unwrap_or(size_str).trim();
        let size = usize::from_str_radix(size_str, 16)
            .map_err(|e| anyhow!("h1 chunk size '{size_str}': {e}"))?;
        if size == 0 {
            break;
        }
        limit.ensure_body((decoded.len() as u64).saturating_add(size as u64))?;
        cursor = line_end + 2;
        while raw.len() - cursor < size + 2 {
            let n = limit
                .timed_read(stream.read(&mut tmp))
                .await?
                .map_err(|e| anyhow!("h1 chunk data: {e}"))?;
            ensure!(n != 0, "h1: unexpected EOF in chunk");
            raw.extend_from_slice(&tmp[..n]);
        }
        ensure!(raw[cursor + size..cursor + size + 2] == *b"\r\n", "h1: invalid chunk terminator");
        decoded.extend_from_slice(&raw[cursor..cursor + size]);
        cursor += size + 2;
        if cursor > 65536 {
            raw.drain(..cursor);
            cursor = 0;
        }
    }
    Ok(decoded)
}
