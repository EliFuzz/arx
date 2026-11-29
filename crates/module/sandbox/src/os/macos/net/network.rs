pub(in crate::os::macos) fn sbpl_netork_build(proxy_port: Option<u16>, allow_sbpl: &str) -> String {
    let mut sbpl = r#"
  (allow mach-lookup
    (global-name "com.apple.logd")
    (global-name "com.apple.system.logger")
    (global-name "com.apple.system.notification_center")
    (global-name "com.apple.system.opendirectoryd.libinfo")
    (global-name "com.apple.system.opendirectoryd.membership")
    (global-name "com.apple.securityd.xpc")
    (global-name "com.apple.SecurityServer")
  )
  (allow ipc-posix-shm)
  (allow ipc-posix-sem)
  (allow system-socket (socket-domain AF_UNIX))
"#
    .to_owned();

    sbpl.extend(
        proxy_port
            .map(|port| format!("(allow network-outbound (remote ip \"localhost:{port}\"))\n")),
    );

    sbpl.push_str(allow_sbpl);
    sbpl
}
