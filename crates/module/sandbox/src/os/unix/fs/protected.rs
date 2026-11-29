use std::path::Path;

pub(in crate::os) fn cwd_denies(cwd: &Path) -> Vec<String> {
    let paths = [
        (".gitconfig", "**/.gitconfig"),
        (".gitmodules", "**/.gitmodules"),
        (".bashrc", "**/.bashrc"),
        (".bash_profile", "**/.bash_profile"),
        (".zshrc", "**/.zshrc"),
        (".zprofile", "**/.zprofile"),
        (".profile", "**/.profile"),
        (".ripgreprc", "**/.ripgreprc"),
        (".mcp.json", "**/.mcp.json"),
        (".agents/**", "**/.agents/**"),
        (".codex/**", "**/.codex/**"),
        (".vscode/**", "**/.vscode/**"),
        (".idea/**", "**/.idea/**"),
        (".claude/commands/**", "**/.claude/commands/**"),
        (".claude/agents/**", "**/.claude/agents/**"),
        (".git/**", "**/.git/**"),
    ];
    paths
        .iter()
        .flat_map(|(relative, glob)| [format!("{}/{relative}", cwd.display()), (*glob).to_owned()])
        .collect::<Vec<_>>()
}
