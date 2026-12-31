//! The git hosts' own command-line tools, `gh` (GitHub) and `glab` (GitLab), as `jef pr` runs
//! them: which tool a host needs, whether it is installed and logged in, how to install it,
//! and the exact arguments for each step. Arguments are built here as plain lists (unit
//! tested); [`Tool::command`] runs them without a shell, with the tool's prompts turned off.

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::forge::{Kind, Web};

/// A host's command-line tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tool {
    Gh,
    Glab,
}

impl Tool {
    /// The tool for a host kind; Bitbucket has none jef uses.
    pub fn for_kind(kind: Kind) -> Option<Tool> {
        match kind {
            Kind::GitHub => Some(Tool::Gh),
            Kind::GitLab => Some(Tool::Glab),
            Kind::Bitbucket => None,
        }
    }

    /// `gh` or `glab`.
    pub fn name(self) -> &'static str {
        match self {
            Tool::Gh => "gh",
            Tool::Glab => "glab",
        }
    }

    /// "pull request" or "merge request".
    pub fn request(self) -> &'static str {
        match self {
            Tool::Gh => "pull request",
            Tool::Glab => "merge request",
        }
    }

    /// The program to run: `JEF_GH` / `JEF_GLAB` when set, else the tool's name.
    pub fn program(self) -> OsString {
        let var = match self {
            Tool::Gh => "JEF_GH",
            Tool::Glab => "JEF_GLAB",
        };
        env::var_os(var)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| self.name().into())
    }

    /// A command for `args`, run in `dir`, with the tool's prompts turned off and no stdin.
    pub fn command(self, args: &[String], dir: &Path) -> Command {
        let mut cmd = Command::new(self.program());
        cmd.args(args).current_dir(dir).stdin(Stdio::null());
        match self {
            Tool::Gh => {
                cmd.env("GH_PROMPT_DISABLED", "1");
            }
            Tool::Glab => {
                cmd.env("NO_PROMPT", "1");
            }
        }
        cmd
    }

    /// True when the tool can be started.
    pub fn installed(self) -> bool {
        Command::new(self.program())
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// True when the tool is logged in to `host`.
    pub fn logged_in(self, host: &str) -> bool {
        Command::new(self.program())
            .args(auth_status_args(host))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env("GH_PROMPT_DISABLED", "1")
            .env("NO_PROMPT", "1")
            .status()
            .is_ok_and(|s| s.success())
    }

    /// How to install the tool on this platform.
    pub fn install_hint(self) -> String {
        install_hint(self, env::consts::OS)
    }

    /// How to log the tool in to `host`.
    pub fn login_hint(self, host: &str) -> String {
        format!("{} auth login --hostname {host}", self.name())
    }
}

/// `auth status --hostname <host>` (the same for both tools).
pub fn auth_status_args(host: &str) -> Vec<String> {
    strings(["auth", "status", "--hostname", host])
}

/// How to install `tool` on `os` (`std::env::consts::OS`).
pub fn install_hint(tool: Tool, os: &str) -> String {
    match (tool, os) {
        (Tool::Gh, "macos") => "brew install gh".to_string(),
        (Tool::Glab, "macos") => "brew install glab".to_string(),
        (Tool::Gh, "windows") => "winget install --id GitHub.cli".to_string(),
        (Tool::Glab, "windows") => "winget install --id GLab.GLab".to_string(),
        (Tool::Gh, _) => "see https://github.com/cli/cli#installation".to_string(),
        (Tool::Glab, _) => "see https://gitlab.com/gitlab-org/cli#installation".to_string(),
    }
}

/// The repository as the tool's `--repo` takes it: `HOST/OWNER/REPO` for gh, the web URL for
/// glab (which accepts the full URL, also for self-hosted instances).
pub fn repo_arg(tool: Tool, web: &Web) -> String {
    match tool {
        Tool::Gh => format!("{}/{}", web.host, web.path),
        Tool::Glab => web.to_string(),
    }
}

/// List the open requests from `branch` into `base`. gh prints the first one's URL (or
/// nothing); glab prints JSON whose first `iid` is the first request's number.
pub fn list_args(tool: Tool, web: &Web, branch: &str, base: &str) -> Vec<String> {
    let repo = repo_arg(tool, web);
    match tool {
        Tool::Gh => strings([
            "pr", "list", "--repo", &repo, "--head", branch, "--base", base, "--state", "open",
            "--json", "url", "--jq", ".[0].url",
        ]),
        Tool::Glab => strings([
            "mr",
            "list",
            "--repo",
            &repo,
            "--source-branch",
            branch,
            "--target-branch",
            base,
            "--output",
            "json",
        ]),
    }
}

/// The URL of the existing request in [`list_args`] output, if there is one.
pub fn existing_url(tool: Tool, web: &Web, output: &str) -> Option<String> {
    match tool {
        Tool::Gh => output
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("http"))
            .map(str::to_string),
        Tool::Glab => json_field(output, "iid").map(|iid| format!("{web}/-/merge_requests/{iid}")),
    }
}

/// glab's call for the logged-in user (JSON with a `username`); gh takes `@me` instead.
pub fn glab_user_args(host: &str) -> Vec<String> {
    strings(["api", "user", "--hostname", host])
}

/// What to put in a request, the same for every repository.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    pub title: String,
    pub body: String,
    pub reviewers: Vec<String>,
    /// Who to assign; empty for nobody.
    pub assignees: Vec<String>,
    pub draft: bool,
    pub labels: Vec<String>,
    /// GitLab: squash commits on merge.
    pub squash: bool,
    /// GitLab: delete the source branch on merge.
    pub delete_branch: bool,
    /// GitHub: turn on auto-merge with squash and branch deletion after creating.
    pub auto_merge: bool,
}

/// Create the request. `assignees` is what the tool takes for this host (`@me` already
/// resolved for glab).
pub fn create_args(
    tool: Tool,
    web: &Web,
    branch: &str,
    base: &str,
    details: &Details,
    assignees: &[String],
) -> Vec<String> {
    let repo = repo_arg(tool, web);
    let mut args = match tool {
        Tool::Gh => strings([
            "pr",
            "create",
            "--repo",
            &repo,
            "--head",
            branch,
            "--base",
            base,
            "--title",
            &details.title,
            "--body",
            &details.body,
        ]),
        Tool::Glab => strings([
            "mr",
            "create",
            "--repo",
            &repo,
            "--source-branch",
            branch,
            "--target-branch",
            base,
            "--title",
            &details.title,
            "--description",
            &details.body,
            "--yes",
        ]),
    };
    let mut list = |flag: &str, values: &[String]| {
        if !values.is_empty() {
            args.push(flag.to_string());
            args.push(values.join(","));
        }
    };
    list("--reviewer", &details.reviewers);
    list("--assignee", assignees);
    list("--label", &details.labels);
    if details.draft {
        args.push("--draft".to_string());
    }
    if tool == Tool::Glab {
        args.push(format!("--squash-before-merge={}", details.squash));
        args.push(format!("--remove-source-branch={}", details.delete_branch));
    }
    args
}

/// Turn on auto-merge for a new GitHub pull request.
pub fn auto_merge_args(web: &Web, url: &str) -> Vec<String> {
    strings([
        "pr",
        "merge",
        url,
        "--repo",
        &repo_arg(Tool::Gh, web),
        "--auto",
        "--squash",
        "--delete-branch",
    ])
}

/// The new request's URL in the tool's output: the last word that starts with `http`.
pub fn created_url(output: &str) -> Option<String> {
    output
        .split_whitespace()
        .rev()
        .find(|w| w.starts_with("https://") || w.starts_with("http://"))
        .map(str::to_string)
}

/// The first value of `"name": value` in JSON text, as a string (quotes removed) or a bare
/// number. Enough for the few fields jef reads, without a JSON library.
pub fn json_field(json: &str, name: &str) -> Option<String> {
    let key = format!("\"{name}\"");
    let mut rest = json;
    while let Some(at) = rest.find(&key) {
        let after = rest[at + key.len()..].trim_start();
        rest = &rest[at + key.len()..];
        let Some(value) = after.strip_prefix(':') else {
            continue;
        };
        let value = value.trim_start();
        if let Some(quoted) = value.strip_prefix('"') {
            let mut out = String::new();
            let mut chars = quoted.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => return Some(out),
                    '\\' => out.extend(chars.next()),
                    c => out.push(c),
                }
            }
            return None;
        }
        let number: String = value.chars().take_while(char::is_ascii_digit).collect();
        return (!number.is_empty()).then_some(number);
    }
    None
}

/// A command line for display, each argument quoted when it needs it.
pub fn display(program: &str, args: &[String]) -> String {
    std::iter::once(program.to_string())
        .chain(args.iter().map(|a| shell_words::quote(a).into_owned()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn strings<const N: usize>(items: [&str; N]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web(host: &str, path: &str) -> Web {
        Web {
            scheme: "https",
            host: host.to_string(),
            path: path.to_string(),
        }
    }

    fn details() -> Details {
        Details {
            title: "Add login".to_string(),
            body: String::new(),
            reviewers: vec!["ana".to_string(), "bo".to_string()],
            assignees: vec![],
            draft: true,
            labels: vec!["feature".to_string()],
            squash: true,
            delete_branch: false,
            auto_merge: false,
        }
    }

    #[test]
    fn tools_per_kind() {
        assert_eq!(Tool::for_kind(Kind::GitHub), Some(Tool::Gh));
        assert_eq!(Tool::for_kind(Kind::GitLab), Some(Tool::Glab));
        assert_eq!(Tool::for_kind(Kind::Bitbucket), None);
    }

    #[test]
    fn install_hints() {
        assert_eq!(install_hint(Tool::Gh, "macos"), "brew install gh");
        assert_eq!(
            install_hint(Tool::Glab, "windows"),
            "winget install --id GLab.GLab"
        );
        assert!(install_hint(Tool::Glab, "linux").contains("gitlab.com/gitlab-org/cli"));
        assert_eq!(
            Tool::Glab.login_hint("git.example.com"),
            "glab auth login --hostname git.example.com"
        );
    }

    #[test]
    fn gh_create() {
        let args = create_args(
            Tool::Gh,
            &web("github.com", "acme/api"),
            "feature",
            "main",
            &details(),
            &["@me".to_string()],
        );
        assert_eq!(
            display("gh", &args),
            "gh pr create --repo github.com/acme/api --head feature --base main \
             --title 'Add login' --body '' --reviewer ana,bo --assignee @me --label feature --draft"
        );
    }

    #[test]
    fn glab_create() {
        let args = create_args(
            Tool::Glab,
            &web("git.example.com", "team/web"),
            "feature",
            "develop",
            &details(),
            &[],
        );
        assert_eq!(
            display("glab", &args),
            "glab mr create --repo https://git.example.com/team/web --source-branch feature \
             --target-branch develop --title 'Add login' --description '' --yes \
             --reviewer ana,bo --label feature --draft \
             '--squash-before-merge=true' '--remove-source-branch=false'"
        );
    }

    #[test]
    fn shell_characters_stay_one_argument() {
        let mut d = details();
        d.title = "Fix $HOME; rm -rf /".to_string();
        let args = create_args(Tool::Gh, &web("github.com", "a/b"), "f", "main", &d, &[]);
        assert!(args.contains(&"Fix $HOME; rm -rf /".to_string()));
    }

    #[test]
    fn listing_and_existing_requests() {
        let w = web("git.example.com", "team/web");
        assert_eq!(
            list_args(Tool::Glab, &w, "feature", "main")[..4],
            strings(["mr", "list", "--repo", "https://git.example.com/team/web"])
        );
        let json = r#"[{"id":991,"iid":42,"author":{"web_url":"x"}}]"#;
        assert_eq!(
            existing_url(Tool::Glab, &w, json).as_deref(),
            Some("https://git.example.com/team/web/-/merge_requests/42")
        );
        assert_eq!(existing_url(Tool::Glab, &w, "[]"), None);
        assert_eq!(
            existing_url(Tool::Gh, &w, "https://github.com/a/b/pull/7\n").as_deref(),
            Some("https://github.com/a/b/pull/7")
        );
        assert_eq!(existing_url(Tool::Gh, &w, "\n"), None);
    }

    #[test]
    fn json_fields() {
        let json = r#"{"id": 3, "username" : "ana \"a\"", "name":"Ana"}"#;
        assert_eq!(json_field(json, "username").as_deref(), Some("ana \"a\""));
        assert_eq!(json_field(json, "id").as_deref(), Some("3"));
        assert_eq!(json_field(json, "missing"), None);
    }

    #[test]
    fn urls_in_output() {
        let out = "Creating merge request for feature into main in team/web\n\n\
                   !42 Add login (feature)\n https://git.example.com/team/web/-/merge_requests/42\n";
        assert_eq!(
            created_url(out).as_deref(),
            Some("https://git.example.com/team/web/-/merge_requests/42")
        );
        assert_eq!(created_url("no url"), None);
    }

    #[test]
    fn auto_merge() {
        assert_eq!(
            display(
                "gh",
                &auto_merge_args(&web("github.com", "a/b"), "https://github.com/a/b/pull/7")
            ),
            "gh pr merge https://github.com/a/b/pull/7 --repo github.com/a/b --auto --squash --delete-branch"
        );
    }
}
