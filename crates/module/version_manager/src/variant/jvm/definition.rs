use anyhow::Result;

use crate::variant::{VersionManager, VersionManagerIssue};

pub const VERSION_MANAGER_MAVEN: VersionManager = VersionManager {
    config_files: &["pom.xml"],
    cmd: "mvn",
    check_args: &[
        "versions:display-dependency-updates",
        "-B",
        "-DprocessDependencyManagement=false",
    ],
    update_args: Some(&["versions:use-latest-releases", "-B", "-q", "-DgenerateBackupPoms=false"]),
    parse: parse_maven,
};

pub const VERSION_MANAGER_GRADLE: VersionManager = VersionManager {
    config_files: &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"],
    cmd: "./gradlew",
    check_args: &["dependencyUpdates", "-DoutputFormatter=plain", "-Drevision=release", "-q"],
    update_args: None,
    parse: parse_gradle,
};

pub const VERSION_MANAGER_SCALA: VersionManager = VersionManager {
    config_files: &["build.sbt"],
    cmd: "sbt",
    check_args: &["--batch", "--no-colors", "dependencyUpdates"],
    update_args: None,
    parse: parse_scala,
};

pub fn parse_maven(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let messages: Vec<_> = stdout
        .lines()
        .filter_map(|line| {
            let (left, right) = line.split_once(" -> ")?;
            let name = left.strip_prefix("[INFO]")?.split_whitespace().next()?;
            let latest = right.split_whitespace().next()?;
            Some(format!("{name}@{latest}"))
        })
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_gradle(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let messages: Vec<_> = stdout
        .lines()
        .take_while(|line| !line.starts_with("Gradle "))
        .filter_map(|line| {
            let (name, versions) = line.trim().strip_prefix("- ")?.split_once(" [")?;
            let (_, latest) = versions.strip_suffix(']')?.split_once(" -> ")?;
            Some(format!("{name}@{latest}"))
        })
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_scala(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let messages: Vec<_> = stdout
        .lines()
        .filter_map(|line| {
            let (name, versions) = line.strip_prefix("[info]")?.split_once(" : ")?;
            let (_, latest) = versions.rsplit_once(" -> ")?;
            Some(format!("{}@{}", name.trim(), latest.trim()))
        })
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}
