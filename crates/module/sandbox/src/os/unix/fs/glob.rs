pub(in crate::os::unix::fs) fn split_glob(path: &str) -> (&str, &str) {
    let Some(glob_at) = path
        .char_indices()
        .find_map(|(index, character)| "*?[]".contains(character).then_some(index))
    else {
        return (path, "");
    };
    let prefix = &path[..glob_at];
    let base_end = if prefix.ends_with('/') {
        prefix.trim_end_matches('/').len()
    } else {
        prefix.rfind('/').unwrap_or(0)
    };
    if base_end == 0 { (path, "") } else { (&path[..base_end], &path[base_end..]) }
}
