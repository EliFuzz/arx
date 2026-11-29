use crate::os::linux::fs::seccomp_syscalls::{COMMON_SYSCALLS, arch_specific_syscalls};
use anyhow::Result;
use libc::EPERM;
use seccompiler::{
    BpfProgram,
    SeccompAction::{Allow, Errno},
    SeccompFilter,
};
use std::collections::BTreeMap;
use std::env::consts::ARCH;
use std::io::{Seek, Write};
use std::os::fd::{AsRawFd, FromRawFd};

pub(in crate::os::linux) fn build_seccomp_bpf() -> Result<BpfProgram> {
    let rules: BTreeMap<i64, Vec<seccompiler::SeccompRule>> =
        COMMON_SYSCALLS.iter().chain(arch_specific_syscalls()).map(|&nr| (nr, vec![])).collect();
    let filter: BpfProgram =
        SeccompFilter::new(rules, Errno(EPERM as u32), Allow, ARCH.try_into()?)?.try_into()?;
    Ok(filter)
}

pub(in crate::os::linux) fn bpf_to_inheritable_fd(bpf: &BpfProgram) -> Result<i32> {
    let fd = unsafe { libc::memfd_create(b"seccomp\0".as_ptr().cast(), 0) };
    if fd < 0 {
        anyhow::bail!("memfd_create failed: {}", std::io::Error::last_os_error());
    }
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    file.write_all(unsafe {
        std::slice::from_raw_parts(
            bpf.as_ptr().cast::<u8>(),
            bpf.len() * std::mem::size_of::<seccompiler::sock_filter>(),
        )
    })?;
    file.seek(std::io::SeekFrom::Start(0))?;
    let raw = file.as_raw_fd();
    unsafe {
        let flags = libc::fcntl(raw, libc::F_GETFD);
        libc::fcntl(raw, libc::F_SETFD, flags & !libc::FD_CLOEXEC);
    }
    std::mem::forget(file);
    Ok(raw)
}
