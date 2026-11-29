use crate::vectorscan::ffi::HS_SUCCESS;
use std::io::{Error, Result};

pub fn check(operation: &'static str, rc: i32, extra_ok: &[i32]) -> Result<()> {
    if rc == HS_SUCCESS as i32 || extra_ok.contains(&rc) {
        return Ok(());
    }
    Err(Error::other(format!("{operation} failed: {rc}")))
}
