use anyhow::{Result, anyhow};
use brotli::Decompressor;
use flate2::read::{DeflateDecoder, GzDecoder, ZlibDecoder};
use std::borrow::Cow;
use std::io::Read;
use zstd::stream::read::Decoder;

const RESERVE: usize = 16 * 1024;
const BROTLI_BUFFER_BYTES: usize = 4096;

pub(in crate::blitz) fn decompress(
    body: &[u8],
    encodings: &str,
    max_output_bytes: u64,
) -> Result<Vec<u8>> {
    if body.is_empty() {
        return Ok(Vec::new());
    }
    encodings
        .rsplit(',')
        .map(|encoding| encoding.trim().to_ascii_lowercase())
        .filter(|encoding| !encoding.is_empty() && encoding != "identity")
        .try_fold(Cow::Borrowed(body), |layer, encoding| {
            decode_layer(&layer, &encoding, max_output_bytes).map(Cow::Owned)
        })
        .map(Cow::into_owned)
}

fn decode_layer(body: &[u8], encoding: &str, max_output_bytes: u64) -> Result<Vec<u8>> {
    match encoding {
        "gzip" | "x-gzip" => read_bounded(GzDecoder::new(body), "gzip", max_output_bytes),
        "deflate" if is_zlib_wrapped(body) => {
            read_bounded(ZlibDecoder::new(body), "deflate", max_output_bytes)
        }
        "deflate" => read_bounded(DeflateDecoder::new(body), "deflate", max_output_bytes),
        "br" => {
            read_bounded(Decompressor::new(body, BROTLI_BUFFER_BYTES), "brotli", max_output_bytes)
        }
        "zstd" | "zstd-compress" => {
            let decoder = Decoder::new(body).map_err(|e| anyhow!("zstd: {e}"))?;
            read_bounded(decoder, "zstd", max_output_bytes)
        }
        other => Err(anyhow!("unsupported encoding: {other}")),
    }
}

fn is_zlib_wrapped(body: &[u8]) -> bool {
    matches!(body, [method, flags, ..]
        if method & 0x0f == 8 && (u16::from(*method) << 8 | u16::from(*flags)) % 31 == 0)
}

fn read_bounded(reader: impl Read, name: &str, max_output_bytes: u64) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(RESERVE);
    reader
        .take(max_output_bytes.saturating_add(1))
        .read_to_end(&mut out)
        .map_err(|e| anyhow!("{name}: {e}"))?;
    if out.len() as u64 > max_output_bytes {
        return Err(anyhow!("{name}: decoded body exceeds {max_output_bytes} bytes"));
    }
    Ok(out)
}
