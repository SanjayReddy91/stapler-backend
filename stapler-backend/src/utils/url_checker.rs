use std::process::Command;

pub fn is_valid_git_url(url: &str) -> bool {
    Command::new("git")
        .args(["ls-remote", url])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}