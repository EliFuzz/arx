use anyhow::{Context, Result, bail};
use std::path::Path;
use tokio::fs::{rename, try_exists};

pub async fn file_rename<P, Q>(from: P, to: Q) -> Result<()>
where
    P: AsRef<Path>,
    Q: AsRef<Path>,
{
    let from = from.as_ref();
    let to = to.as_ref();

    if !try_exists(from).await.unwrap_or(false) {
        bail!("path does not exist: {}", from.display());
    }

    rename(from, to)
        .await
        .with_context(|| format!("io error renaming {} to {}", from.display(), to.display()))?;

    Ok(())
}
