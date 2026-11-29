use crate::config::EnvironmentConfig;
use anyhow::{Result, bail};
use std::env::var_os;
use std::ffi::OsString;

pub(in crate::os) fn capture_environment(
    config: Option<&EnvironmentConfig>,
) -> Result<Option<Vec<(OsString, OsString)>>> {
    config
        .map(|config| {
            config.allow.iter().try_fold(
                None,
                |environment: Option<Vec<(OsString, OsString)>>, item| {
                    if item.name.is_empty() || item.name.contains(['=', '\0']) {
                        bail!("environment.allow contains invalid name");
                    }
                    let Some(value) = var_os(&item.name) else {
                        return Ok(environment);
                    };
                    let mut environment =
                        environment.unwrap_or_else(|| Vec::with_capacity(config.allow.len()));
                    environment.push((item.name.clone().into(), value));
                    Ok(Some(environment))
                },
            )
        })
        .transpose()
        .map(Option::flatten)
}
