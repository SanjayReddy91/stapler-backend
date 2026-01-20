use std::process::Command;

/// Checks whether a given git URL is valid by running `git ls-remote`.
pub fn is_valid_git_url(url: &str) -> bool {
    Command::new("git")
        .args(["ls-remote", url])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Extracts the owner and repo name from a GitHub URL as (&str, &str).
pub fn extract_github_owner_repo(url: &str) -> Option<(&str, &str)> {
    // Remove any trailing slash
    let url = url.strip_suffix('/').unwrap_or(url);
    let prefix = "https://github.com/";
    if let Some(rest) = url.strip_prefix(prefix) {
        let mut parts = rest.split('/');
        if let (Some(owner), Some(repo)) = (parts.next(), parts.next()) {
            // There may not be more path segments after repo (ignore them)
            if !owner.is_empty() && !repo.is_empty() {
                return Some((owner, repo));
            }
        }
    }
    None
}
