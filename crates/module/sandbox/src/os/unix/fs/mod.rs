mod glob;
pub(in crate::os) mod path;
mod protected;

pub(in crate::os) use protected::cwd_denies;
