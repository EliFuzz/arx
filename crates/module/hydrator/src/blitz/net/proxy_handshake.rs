use crate::blitz::net::proxy::ProxyAuth;
use anyhow::{Result, anyhow, ensure};
use base64::engine::general_purpose::STANDARD;
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub(in crate::blitz) async fn http_connect<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    target: SocketAddr,
    auth: &ProxyAuth,
) -> Result<()> {
    let mut req = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    if let ProxyAuth::UserPass(user, pass) = auth {
        let token = base64::Engine::encode(&STANDARD, format!("{user}:{pass}"));
        req.push_str(&format!("Proxy-Authorization: Basic {token}\r\n"));
    }
    req.push_str("Proxy-Connection: keep-alive\r\n\r\n");
    stream.write_all(req.as_bytes()).await.map_err(|e| anyhow!("proxy connect write: {e}"))?;
    let mut buf = Vec::with_capacity(512);
    let mut tmp = [0u8; 256];
    loop {
        let n = stream.read(&mut tmp).await.map_err(|e| anyhow!("proxy connect read: {e}"))?;
        ensure!(n != 0, "proxy closed before response");
        buf.extend_from_slice(&tmp[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        ensure!(buf.len() <= 8192, "proxy response too large");
    }
    let status = String::from_utf8_lossy(&buf).lines().next().unwrap_or_default().to_owned();
    ensure!(status.split_whitespace().nth(1) == Some("200"), "proxy connect denied: {status}");
    Ok(())
}

pub(in crate::blitz) async fn socks5_handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    address: &[u8],
    port: u16,
    auth: &ProxyAuth,
) -> Result<()> {
    let methods: &[u8] = match auth {
        ProxyAuth::None => &[0x00],
        ProxyAuth::UserPass(_, _) => &[0x02],
    };
    let mut greet = vec![0x05, methods.len() as u8];
    greet.extend_from_slice(methods);
    stream.write_all(&greet).await.map_err(|e| anyhow!("socks5 greet write: {e}"))?;
    let mut resp = [0u8; 2];
    stream.read_exact(&mut resp).await.map_err(|e| anyhow!("socks5 greet read: {e}"))?;
    ensure!(resp[0] == 0x05, "socks5 bad version {}", resp[0]);
    ensure!(resp[1] != 0xFF, "socks5 auth rejected");
    if resp[1] == 0x02 {
        let (user, pass) = match auth {
            ProxyAuth::UserPass(user, pass) => (user.as_bytes(), pass.as_bytes()),
            _ => return Err(anyhow!("socks5 selected auth but no creds")),
        };
        ensure!(user.len() <= 255 && pass.len() <= 255, "socks5 creds too long");
        let mut req = vec![0x01, user.len() as u8];
        req.extend_from_slice(user);
        req.push(pass.len() as u8);
        req.extend_from_slice(pass);
        stream.write_all(&req).await.map_err(|e| anyhow!("socks5 auth write: {e}"))?;
        let mut auth_resp = [0u8; 2];
        stream.read_exact(&mut auth_resp).await.map_err(|e| anyhow!("socks5 auth read: {e}"))?;
        ensure!(auth_resp[1] == 0x00, "socks5 auth denied");
    }
    let mut req = vec![0x05, 0x01, 0x00];
    req.extend_from_slice(address);
    req.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&req).await.map_err(|e| anyhow!("socks5 connect write: {e}"))?;
    let mut head = [0u8; 4];
    stream.read_exact(&mut head).await.map_err(|e| anyhow!("socks5 connect read: {e}"))?;
    ensure!(head[0] == 0x05 && head[1] == 0x00, "socks5 connect denied");
    let bound = match head[3] {
        0x01 => 4,
        0x04 => 16,
        0x03 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len).await.map_err(|e| anyhow!("socks5 bound read: {e}"))?;
            len[0] as usize
        }
        other => return Err(anyhow!("socks5 bad atyp {other}")),
    };
    let mut tail = vec![0u8; bound + 2];
    stream.read_exact(&mut tail).await.map_err(|e| anyhow!("socks5 bound tail: {e}"))?;
    Ok(())
}
