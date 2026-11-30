use crate::variant::VersionManager;

pub fn version_managers() -> &'static [&'static VersionManager] {
    VERSION_MANAGERS
}

const VERSION_MANAGERS: &[&VersionManager] = &[
    #[cfg(feature = "module-version-manager-go")]
    &crate::variant::go::VERSION_MANAGER_GO,
    #[cfg(feature = "module-version-manager-jvm")]
    &crate::variant::jvm::VERSION_MANAGER_MAVEN,
    #[cfg(feature = "module-version-manager-jvm")]
    &crate::variant::jvm::VERSION_MANAGER_GRADLE,
    #[cfg(feature = "module-version-manager-jvm")]
    &crate::variant::jvm::VERSION_MANAGER_SCALA,
    #[cfg(feature = "module-version-manager-node")]
    &crate::variant::node::VERSION_MANAGER_PNPM,
    #[cfg(feature = "module-version-manager-node")]
    &crate::variant::node::VERSION_MANAGER_YARN,
    #[cfg(feature = "module-version-manager-node")]
    &crate::variant::node::VERSION_MANAGER_NPM,
    #[cfg(feature = "module-version-manager-python")]
    &crate::variant::python::VERSION_MANAGER_UV,
    #[cfg(feature = "module-version-manager-python")]
    &crate::variant::python::VERSION_MANAGER_POETRY,
    #[cfg(feature = "module-version-manager-python")]
    &crate::variant::python::VERSION_MANAGER_PIP,
    #[cfg(feature = "module-version-manager-rust")]
    &crate::variant::rust::VERSION_MANAGER_RUST,
];
