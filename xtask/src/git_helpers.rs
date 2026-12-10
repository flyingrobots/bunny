use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn git_command(root: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(root);
    // A hook runs with these set for the repository being committed. `root` names the
    // repository this command must act on, so a stale selector would redirect it (and
    // the fixture repositories the tests create) into the caller's repository.
    for key in ["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR"] {
        command.env_remove(key);
    }
    sanitize_inherited_git_index(root, &mut command);
    command
}

fn sanitize_inherited_git_index(root: &Path, command: &mut Command) {
    let Ok(index) = std::env::var("GIT_INDEX_FILE") else {
        return;
    };
    if should_remove_inherited_git_index(root, &index) {
        command.env_remove("GIT_INDEX_FILE");
    }
}

fn should_remove_inherited_git_index(root: &Path, index: &str) -> bool {
    let index_path = PathBuf::from(index);
    let absolute_index = if index_path.is_absolute() { index_path } else { root.join(index_path) };
    !absolute_index.starts_with(root.join(".git"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_repository_selectors_are_removed() {
        let command = git_command(Path::new("/repo"));
        let removed: Vec<String> = command
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(key, _)| key.to_string_lossy().into_owned())
            .collect();

        for key in ["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR"] {
            assert!(
                removed.iter().any(|name| name == key),
                "git_command must clear inherited {key}, removed: {removed:?}"
            );
        }
    }

    #[test]
    fn external_git_index_is_removed() {
        let root = Path::new("/repo");

        assert!(should_remove_inherited_git_index(root, "/tmp/external-index"));
        assert!(should_remove_inherited_git_index(root, "external-index"));
        assert!(!should_remove_inherited_git_index(root, "/repo/.git/index"));
        assert!(!should_remove_inherited_git_index(root, ".git/worktrees/feature/index"));
    }
}
