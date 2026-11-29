use crate::os::macos::net::proxy::net::with_timeout;
use crate::os::macos::net::proxy::server::State;
use anyhow::{Result, bail};
use fast_socks5::ReplyError::CommandNotSupported;
use fast_socks5::Socks5Command::TCPConnect;
use fast_socks5::server::Socks5ServerProtocol;
use fast_socks5::util::target_addr::TargetAddr::{Domain, Ip};
use tokio::io::copy_bidirectional;
use tokio::net::TcpStream;

pub(in crate::os::macos::net::proxy) async fn socks(
    mut client: TcpStream,
    state: State,
) -> Result<()> {
    let credentials = state.credentials.clone();
    let handshake = Socks5ServerProtocol::accept_password_auth(client, move |user, password| {
        credentials.matches(user.as_bytes(), password.as_bytes())
    });
    let (protocol, _) = with_timeout(state.timeout, handshake).await?;
    let (protocol, command, target) = with_timeout(state.timeout, protocol.read_command()).await?;
    if command != TCPConnect {
        protocol.reply_error(&CommandNotSupported).await?;
        bail!("only SOCKS5 CONNECT is supported");
    }
    let (host, port) = match target {
        Ip(address) => (address.ip().to_string(), address.port()),
        Domain(host, port) => (host, port),
    };
    let mut upstream = with_timeout(state.timeout, state.policy.connect(&host, port)).await?;
    client = protocol.reply_success(upstream.local_addr()?).await?;
    with_timeout(state.timeout, copy_bidirectional(&mut client, &mut upstream)).await?;
    Ok(())
}
