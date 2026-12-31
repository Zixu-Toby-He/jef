//! What `jef compare` and `jef pr` both need to know about a repository's origin: its web
//! address and host kind, which branches it has, and the base branch to use. One
//! `git ls-remote` per repository.

use std::collections::BTreeMap;

use crate::forge::{self, Kind, Web};
use crate::git::Git;

/// A repository's origin, as far as comparing and requesting are concerned.
#[derive(Debug, Clone)]
pub struct Origin {
    pub web: Web,
    pub kind: Kind,
    /// The branch names origin has, of those asked about.
    pub heads: Vec<String>,
    /// The base branch: the one given, else the repository's default; `None` when origin has
    /// no default branch (no HEAD, `main` or `master`).
    pub base: Option<String>,
}

impl Origin {
    /// True when origin has `branch`.
    pub fn has(&self, branch: &str) -> bool {
        self.heads.iter().any(|h| h == branch)
    }
}

/// Why there is no [`Origin`] to work with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The repository does not apply (no origin, not a web host, unknown host kind).
    Skip(String),
    /// Origin could not be reached.
    Fail(String),
}

/// Look up origin for `branch` and `base` (or the default base when `base` is `None`).
pub fn lookup(
    git: &Git,
    branch: &str,
    base: Option<&str>,
    forges: &BTreeMap<String, String>,
) -> Result<Origin, Problem> {
    // the raw setting: `git remote get-url` would apply url.<base>.insteadOf rewriting
    let Some(remote) = git
        .stdout(["config", "--get", "remote.origin.url"])
        .filter(|u| !u.is_empty())
    else {
        return Err(Problem::Skip("no origin remote".to_string()));
    };
    let web = forge::web(&remote).map_err(|e| Problem::Skip(e.to_string()))?;
    let kind = forge::kind(&web.host, forges).map_err(|e| Problem::Skip(e.to_string()))?;

    let mut refs = vec![format!("refs/heads/{branch}")];
    match base {
        Some(base) => refs.push(format!("refs/heads/{base}")),
        None => refs.extend([
            "HEAD".to_string(),
            "refs/heads/main".to_string(),
            "refs/heads/master".to_string(),
        ]),
    }
    let mut ls_args = vec![
        "ls-remote".to_string(),
        "--symref".to_string(),
        "origin".to_string(),
    ];
    ls_args.extend(refs);
    let listing = match git.output(&ls_args) {
        Ok(out) if out.success => out.stdout,
        _ => return Err(Problem::Fail("Could not reach origin".to_string())),
    };
    let heads = remote_heads(&listing);
    let base = match base {
        Some(base) => Some(base.to_string()),
        None => default_base(git, &listing, &heads),
    };
    Ok(Origin {
        web,
        kind,
        heads,
        base,
    })
}

/// The branch names in `git ls-remote` output.
fn remote_heads(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter_map(|line| line.split('\t').nth(1))
        .filter_map(|r| r.strip_prefix("refs/heads/"))
        .map(str::to_string)
        .collect()
}

/// The repository's default branch: the local origin/HEAD, else origin's HEAD from the
/// listing, else `main`, else `master` (whichever origin has).
fn default_base(git: &Git, listing: &str, heads: &[String]) -> Option<String> {
    let local = git
        .stdout([
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ])
        .and_then(|r| r.strip_prefix("origin/").map(str::to_string))
        .filter(|r| !r.is_empty());
    let remote_head = || {
        listing.lines().find_map(|line| {
            let (target, name) = line.strip_prefix("ref: ")?.split_once('\t')?;
            (name == "HEAD")
                .then(|| target.strip_prefix("refs/heads/").map(str::to_string))
                .flatten()
        })
    };
    let has = |name: &str| heads.iter().any(|h| h == name);
    local.or_else(remote_head).or_else(|| {
        ["main", "master"]
            .into_iter()
            .find(|b| has(b))
            .map(str::to_string)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "ref: refs/heads/trunk\tHEAD\n\
        1111111111111111111111111111111111111111\tHEAD\n\
        2222222222222222222222222222222222222222\trefs/heads/feature/x\n\
        3333333333333333333333333333333333333333\trefs/heads/master\n";

    #[test]
    fn heads_from_listing() {
        assert_eq!(remote_heads(LISTING), ["feature/x", "master"]);
    }
}
