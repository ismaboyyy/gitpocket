pub(crate) fn split_repo(full_name: &str) -> Result<(&str, &str), String> {
    let valid = |part: &str| {
        part.chars().any(|c| c != '.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    match full_name.split_once('/') {
        Some((owner, name)) if valid(owner) && valid(name) => Ok((owner, name)),
        _ => Err("Invalid repository name.".into()),
    }
}

// Only the first fetch URL of origin identifies the checkout. A fork may
// also have an upstream remote pointing at a different GitHub repository.
pub(crate) fn github_origin(config: &str) -> Option<String> {
    let mut in_origin = false;
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            in_origin = line.split_once(']').is_some_and(|(section, _)| {
                let mut parts = section[1..].split_whitespace();
                parts.next().is_some_and(|s| s.eq_ignore_ascii_case("remote"))
                    && parts.next() == Some("\"origin\"")
                    && parts.next().is_none()
            });
        } else if in_origin {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if key.trim().eq_ignore_ascii_case("url") {
                let url = value.split(['#', ';']).next()?.trim().trim_matches('"');
                return github_repo(url);
            }
        }
    }
    None
}

fn github_repo(url: &str) -> Option<String> {
    let (authority, path) = match url.split_once("://") {
        Some(("https" | "http" | "ssh" | "git", rest)) => rest.split_once('/')?,
        Some(_) => return None,
        None => url.split_once(':')?, // SCP-style git@github.com:owner/name
    };
    if authority.contains('/') {
        return None;
    }
    let host = authority.rsplit('@').next()?;
    let host = match host.split_once(':') {
        Some((host, port)) => {
            port.parse::<u16>().ok()?;
            host
        }
        None => host,
    };
    if !host.eq_ignore_ascii_case("github.com") {
        return None;
    }
    let path = path.trim_end_matches('/');
    let name = path.strip_suffix(".git").unwrap_or(path);
    split_repo(name).ok()?;
    Some(name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::github_origin;

    #[test]
    fn fork_is_only_matched_to_origin() {
        let config = r#"
            [remote "upstream"]
                url = https://github.com/team/project.git
            [remote "origin"]
                fetch = +refs/heads/*:refs/remotes/origin/*
                url = git@github.com:me/project.git
            [remote "backup"]
                url = git@github.com:other/project.git
        "#;
        assert_eq!(github_origin(config).as_deref(), Some("me/project"));
    }

    #[test]
    fn ignores_unrelated_remotes() {
        let other = "[remote \"upstream\"]\nurl = https://github.com/team/project";
        assert_eq!(github_origin(other), None);
        assert_eq!(github_origin(&format!("[remote \"origin\"]\n{other}")), None);
    }

    #[test]
    fn uses_the_first_fetch_url_even_if_origin_has_multiple_urls() {
        let config = r#"
            [remote "origin"]
                pushurl = git@github.com:me/mirror.git
                url = https://example.org/me/project
                url = https://github.com/me/project
        "#;
        assert_eq!(github_origin(config), None);
    }

    #[test]
    fn rejects_invalid_github_origins() {
        for url in [
            "https://notgithub.com/me/project",
            "https://example.org/github.com/me/project",
            "https://github.com/me/project/extra",
            "https://github.com/me",
        ] {
            let config = format!("[remote \"origin\"]\nurl = {url}");
            assert_eq!(github_origin(&config), None, "{url}");
        }
    }

    #[test]
    fn normalizes_github_urls() {
        for url in [
            "https://GitHub.com/Me/Project.git/",
            "https://me@github.com/me/project",
            "git@github.com:Me/Project.git",
            "ssh://git@github.com:22/me/project.git",
            "git://github.com/me/project",
        ] {
            let config = format!("[remote \"origin\"]\n\turl = {url}");
            assert_eq!(github_origin(&config).as_deref(), Some("me/project"), "{url}");
        }
    }
}
