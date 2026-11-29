use crate::ExecOutput;
use crate::config::SandboxConfig;
use crate::os::macos::fs::{sbpl_exec, sbpl_fs_build};
use crate::os::macos::net::{Policy, Proxy, sbpl_netork_build};
use crate::os::macos::sbpl_base::sbpl_build;
use crate::os::unix::environment::capture_environment;
use anyhow::Result;
use std::path::PathBuf;

pub(in crate::os) async fn sandbox_exec_macos(
    config: &SandboxConfig,
    cwd: PathBuf,
    command: &str,
) -> Result<ExecOutput> {
    let (policy, allow_sbpl) =
        Policy::build(config.network.as_ref().and_then(|n| n.allow.as_deref()), &cwd).await?;
    let proxy = if policy.is_empty() {
        None
    } else {
        Some(Proxy::start(policy, config.network.as_ref().map(|network| network.timeout)).await?)
    };
    let mut environment = capture_environment(config.environment.as_ref())?;
    if let Some(proxy) = &proxy {
        environment.get_or_insert_with(Vec::new).extend(proxy.environment());
    }
    let result = async {
        let sbpl_fs = sbpl_fs_build(config.filesystem.as_ref(), &cwd).await?;
        let sbpl_net = sbpl_netork_build(proxy.as_ref().map(Proxy::port), &allow_sbpl);
        let sbpl = sbpl_build(&sbpl_fs, &sbpl_net);
        sbpl_exec(
            &sbpl,
            &cwd,
            command,
            config.filesystem.as_ref().map(|config| config.timeout),
            environment.as_deref(),
        )
        .await
    }
    .await;
    if let Some(proxy) = proxy {
        proxy.close().await;
    }
    let output = result?;
    let success = output.status.success();
    Ok(ExecOutput {
        success,
        message: String::from_utf8_lossy(if success { &output.stdout } else { &output.stderr })
            .into_owned(),
    })
}
