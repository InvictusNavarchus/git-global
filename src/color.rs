//! ANSI color handling and output styling for git-global.

use std::env;
use std::fmt;

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const BOLD_RED: &str = "\x1b[1;31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const BOLD_CYAN: &str = "\x1b[1;36m";

/// Controls when ANSI color escape sequences are emitted.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorMode {
    /// Emit color when output is a terminal (unless `NO_COLOR` or `TERM=dumb`).
    #[default]
    Auto,
    /// Always emit color.
    Always,
    /// Never emit color.
    Never,
}

impl ColorMode {
    /// Parses a color mode string (supports `auto`, `always`/`true`, and
    /// `never`/`false`, case-insensitively, matching Git's `color.ui` values).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(ColorMode::Auto),
            "always" | "true" => Some(ColorMode::Always),
            "never" | "false" => Some(ColorMode::Never),
            _ => None,
        }
    }

    /// Returns whether ANSI colors should be emitted for an output stream.
    pub fn should_color(self, is_terminal: bool) -> bool {
        let no_color = env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        let term = env::var("TERM").ok();
        self.should_color_with(is_terminal, no_color, term.as_deref())
    }

    fn should_color_with(
        self,
        is_terminal: bool,
        no_color: bool,
        term: Option<&str>,
    ) -> bool {
        match self {
            ColorMode::Always => true,
            ColorMode::Never => false,
            ColorMode::Auto => is_terminal && !no_color && term != Some("dumb"),
        }
    }
}

impl fmt::Display for ColorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorMode::Auto => write!(f, "auto"),
            ColorMode::Always => write!(f, "always"),
            ColorMode::Never => write!(f, "never"),
        }
    }
}

/// Formats a repository header line.
///
/// Repo paths that introduce detail lines (e.g. `status`, `stashed`, `remotes`)
/// are highlighted in bold cyan; standalone path lists stay plain.
pub fn format_repo_header(repo: &str, has_details: bool) -> String {
    if has_details {
        format!("{BOLD_CYAN}{repo}{RESET}")
    } else {
        repo.to_string()
    }
}

/// Formats a top-level report message line (e.g. `info` or `remotes --hosts`).
pub fn format_message(msg: &str) -> String {
    if msg.starts_with("git-global ")
        || (msg.len() >= 3 && msg.bytes().all(|b| b == b'='))
    {
        return format!("{BOLD}{msg}{RESET}");
    }

    // `info` key/value lines: `Label: value` or `Ignored patterns:`
    if !msg.starts_with(' ')
        && let Some((label, rest)) = msg.split_once(':')
        && !label.is_empty()
        && (rest.is_empty() || rest.starts_with(' '))
    {
        return format!("{CYAN}{label}:{RESET}{rest}");
    }

    // `remotes --hosts` lines: `github.com (12 repos)`
    if let Some((host, count)) = msg.rsplit_once(" (")
        && (count.ends_with(" repo)") || count.ends_with(" repos)"))
    {
        return format!("{CYAN}{host}{RESET} {DIM}({count}{RESET}");
    }

    msg.to_string()
}

/// Formats a single per-repo detail line.
pub fn format_repo_line(line: &str) -> String {
    if let Some(styled) = try_format_status_line(line) {
        return styled;
    }
    if let Some(styled) = try_format_stash_line(line) {
        return styled;
    }
    if let Some(styled) = try_format_head_line(line) {
        return styled;
    }
    if let Some(styled) = try_format_remote_line(line) {
        return styled;
    }
    line.to_string()
}

/// Formats an error message for `stderr`.
pub fn format_error(err: &str) -> String {
    format!("{RED}{err}{RESET}")
}

fn is_status_char(b: u8) -> bool {
    matches!(
        b,
        b' ' | b'A' | b'M' | b'D' | b'R' | b'T' | b'C' | b'?' | b'!'
    )
}

fn try_format_status_line(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    if bytes.len() < 4 || bytes[2] != b' ' {
        return None;
    }
    let x = bytes[0];
    let y = bytes[1];
    if !is_status_char(x) || !is_status_char(y) || (x == b' ' && y == b' ') {
        return None;
    }
    let path = &line[3..];
    let styled_x = match x as char {
        ' ' => " ".to_string(),
        '?' => format!("{MAGENTA}?{RESET}"),
        'C' => format!("{BOLD_RED}C{RESET}"),
        '!' => format!("{DIM}!{RESET}"),
        c => format!("{GREEN}{c}{RESET}"),
    };
    let styled_y = match y as char {
        ' ' => " ".to_string(),
        '?' => format!("{MAGENTA}?{RESET}"),
        'C' => format!("{BOLD_RED}C{RESET}"),
        '!' => format!("{DIM}!{RESET}"),
        'D' => format!("{RED}D{RESET}"),
        c => format!("{YELLOW}{c}{RESET}"),
    };
    Some(format!("{styled_x}{styled_y} {path}"))
}

fn try_format_stash_line(line: &str) -> Option<String> {
    if !line.starts_with("stash@{") {
        return None;
    }
    let (prefix, rest) = line.split_once(": ")?;
    Some(format!("{YELLOW}{prefix}:{RESET} {rest}"))
}

fn try_format_head_line(line: &str) -> Option<String> {
    let rest = line.strip_prefix("HEAD\t")?;
    if let Some((branch, upstream)) = rest.split_once(" -> ") {
        return Some(format!(
            "{YELLOW}HEAD{RESET}\t{GREEN}{branch}{RESET} {DIM}->{RESET} \
             {CYAN}{upstream}{RESET}"
        ));
    }
    if let Some(branch) = rest.strip_suffix(" (no upstream)") {
        return Some(format!(
            "{YELLOW}HEAD{RESET}\t{GREEN}{branch}{RESET} \
             {YELLOW}(no upstream){RESET}"
        ));
    }
    Some(format!("{YELLOW}HEAD{RESET}\t{YELLOW}{rest}{RESET}"))
}

fn try_format_remote_line(line: &str) -> Option<String> {
    let (name, rest) = line.split_once('\t')?;
    let (before_head, head_suffix) = match rest.rsplit_once(" [HEAD: ") {
        Some((url_part, branch_part)) if branch_part.ends_with(']') => (
            url_part,
            Some(format!("{CYAN} [HEAD: {branch_part}{RESET}")),
        ),
        _ => (rest, None),
    };
    let styled_url = if let Some(url) = before_head.strip_suffix(" (fetch)") {
        format!("{url} {DIM}(fetch){RESET}")
    } else if let Some(url) = before_head.strip_suffix(" (push)") {
        format!("{url} {DIM}(push){RESET}")
    } else {
        before_head.to_string()
    };
    let suffix = head_suffix.unwrap_or_default();
    Some(format!("{YELLOW}{name}{RESET}\t{styled_url}{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_mode_parse() {
        assert_eq!(ColorMode::parse("auto"), Some(ColorMode::Auto));
        assert_eq!(ColorMode::parse("AUTO"), Some(ColorMode::Auto));
        assert_eq!(ColorMode::parse("always"), Some(ColorMode::Always));
        assert_eq!(ColorMode::parse("true"), Some(ColorMode::Always));
        assert_eq!(ColorMode::parse("never"), Some(ColorMode::Never));
        assert_eq!(ColorMode::parse("false"), Some(ColorMode::Never));
        assert_eq!(ColorMode::parse("invalid"), None);
    }

    #[test]
    fn test_should_color_with() {
        assert!(ColorMode::Auto.should_color_with(true, false, Some("xterm")));
        assert!(!ColorMode::Auto.should_color_with(
            false,
            false,
            Some("xterm")
        ));
        assert!(!ColorMode::Auto.should_color_with(true, true, Some("xterm")));
        assert!(!ColorMode::Auto.should_color_with(true, false, Some("dumb")));
        assert!(ColorMode::Always.should_color_with(false, true, Some("dumb")));
        assert!(!ColorMode::Never.should_color_with(
            true,
            false,
            Some("xterm")
        ));
    }

    #[test]
    fn test_format_status_lines() {
        assert_eq!(
            format_repo_line("M  src/main.rs"),
            format!("{GREEN}M{RESET}  src/main.rs")
        );
        assert_eq!(
            format_repo_line(" M src/main.rs"),
            format!(" {YELLOW}M{RESET} src/main.rs")
        );
        assert_eq!(
            format_repo_line(" D src/main.rs"),
            format!(" {RED}D{RESET} src/main.rs")
        );
        assert_eq!(
            format_repo_line("AM src/main.rs"),
            format!("{GREEN}A{RESET}{YELLOW}M{RESET} src/main.rs")
        );
        assert_eq!(
            format_repo_line("?? untracked.txt"),
            format!("{MAGENTA}?{RESET}{MAGENTA}?{RESET} untracked.txt")
        );
        assert_eq!(
            format_repo_line("CC conflict.rs"),
            format!("{BOLD_RED}C{RESET}{BOLD_RED}C{RESET} conflict.rs")
        );
        assert_eq!(
            format_repo_line("!! ignored.log"),
            format!("{DIM}!{RESET}{DIM}!{RESET} ignored.log")
        );
    }

    #[test]
    fn test_format_stash_line() {
        assert_eq!(
            format_repo_line("stash@{0}: WIP on master: abc1234 msg"),
            format!("{YELLOW}stash@{{0}}:{RESET} WIP on master: abc1234 msg")
        );
    }

    #[test]
    fn test_format_remote_and_head_lines() {
        assert_eq!(
            format_repo_line("HEAD\tmain -> origin/main"),
            format!(
                "{YELLOW}HEAD{RESET}\t{GREEN}main{RESET} {DIM}->{RESET} \
                 {CYAN}origin/main{RESET}"
            )
        );
        assert_eq!(
            format_repo_line("HEAD\tfeature (no upstream)"),
            format!(
                "{YELLOW}HEAD{RESET}\t{GREEN}feature{RESET} \
                 {YELLOW}(no upstream){RESET}"
            )
        );
        assert_eq!(
            format_repo_line(
                "origin\thttps://github.com/peap/git-global (fetch) [HEAD: master]"
            ),
            format!(
                "{YELLOW}origin{RESET}\thttps://github.com/peap/git-global \
                 {DIM}(fetch){RESET}{CYAN} [HEAD: master]{RESET}"
            )
        );
    }

    #[test]
    fn test_format_messages() {
        assert_eq!(
            format_message("Number of repos: 42"),
            format!("{CYAN}Number of repos:{RESET} 42")
        );
        assert_eq!(
            format_message("github.com (5 repos)"),
            format!("{CYAN}github.com{RESET} {DIM}(5 repos){RESET}")
        );
    }
}
