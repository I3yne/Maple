//! `maple.config`: line-oriented key/value format (not TOML).
use crate::diagnostics::*;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Server,
    Client,
    Shared,
}
impl Side {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Server => "server",
            Self::Client => "client",
            Self::Shared => "shared",
        }
    }
    pub fn sees(&self, other: &Self) -> bool {
        *self == *other || *other == Self::Shared
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Debug,
    Release,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub src: PathBuf,
    pub out: PathBuf,
    pub project: PathBuf,
    pub cache: PathBuf,
    pub mode: Mode,
    pub default_side: Option<Side>,
    pub tags: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            src: "src".into(),
            out: "out".into(),
            project: "default.project.json".into(),
            cache: ".maple".into(),
            mode: Mode::Debug,
            default_side: Some(Side::Shared),
            tags: vec![],
        }
    }
}

pub const DEFAULT_CONFIG: &str = include_str!("../data/default.config");

impl Config {
    pub fn load(root: &Path) -> Result<(Self, Diagnostics)> {
        let path = root.join("maple.config");
        let text = crate::paths::read_text(&path).map_err(|e| {
            Diagnostics::from(Diagnostic::error(
                "MAPLE0002",
                &path,
                "",
                Span::new("", 0, 0),
                format!("cannot read config: {e}"),
                "run maple init or select a project containing maple.config",
            ))
        })?;
        Self::parse(&path, &text)
    }

    pub fn parse(path: &Path, text: &str) -> Result<(Self, Diagnostics)> {
        let mut c = Self::default();
        let mut ds = Diagnostics::default();
        let mut seen = BTreeMap::new();
        for (i, line) in text.lines().enumerate() {
            let line = strip_comment(line).trim();
            if line.is_empty() {
                continue;
            }
            let at = Span::line(text, i + 1);
            if !balanced_quotes(line) {
                ds.push(Diagnostic::error(
                    "MAPLE0001",
                    path,
                    text,
                    at,
                    "unterminated quoted value",
                    "close the quote on the same line",
                ));
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                ds.push(Diagnostic::error(
                    "MAPLE0001",
                    path,
                    text,
                    at,
                    "expected key = value",
                    "write one setting per line, for example mode = debug",
                ));
                continue;
            };
            let key = key.trim();
            let raw_value = value.trim();
            let value_owned = if key == "tags" {
                raw_value.to_owned()
            } else {
                unquote(raw_value)
            };
            let value = value_owned.as_str();
            if seen.insert(key, i + 1).is_some() {
                ds.push(Diagnostic::error(
                    "MAPLE0001",
                    path,
                    text,
                    at,
                    format!("duplicate key '{key}'"),
                    "keep one declaration of each key",
                ));
                continue;
            }
            let mut bad = |message: String, fix: &str| {
                ds.push(Diagnostic::error(
                    "MAPLE0001",
                    path,
                    text,
                    at.clone(),
                    message,
                    fix,
                ))
            };
            match key {
                "src" => c.src = value.into(),
                "out" => c.out = value.into(),
                "project" => c.project = value.into(),
                "cache" => c.cache = value.into(),
                "mode" => match value {
                    "debug" => c.mode = Mode::Debug,
                    "release" => c.mode = Mode::Release,
                    _ => bad("unknown mode".into(), "use debug or release"),
                },
                "defaultSide" => match value {
                    "shared" => c.default_side = Some(Side::Shared),
                    "none" => c.default_side = None,
                    _ => bad("unknown defaultSide".into(), "use shared or none"),
                },
                "tags" => c.tags = split_list(value.trim()),
                _ => {
                    let suggestion = did_you_mean(
                        key,
                        DEFAULT_CONFIG
                            .lines()
                            .filter_map(|l| strip_comment(l).split_once('='))
                            .map(|(k, _)| k.trim())
                            .collect::<Vec<_>>(),
                    );
                    bad(
                        format!("unknown config key '{key}'"),
                        &suggestion
                            .map(|s| format!("did you mean '{s}'?"))
                            .unwrap_or_else(|| {
                                "remove this key or see docs/GETTING_STARTED.md".into()
                            }),
                    );
                }
            }
        }
        for (name, p) in [("src", &c.src), ("out", &c.out), ("cache", &c.cache)] {
            if p.as_os_str().is_empty()
                || p.is_absolute()
                || p.components().any(|x| x == std::path::Component::ParentDir)
            {
                ds.push(Diagnostic::error(
                    "MAPLE0001",
                    path,
                    text,
                    Span::line(text, 1),
                    format!("'{name}' must be a nonempty relative path inside the project"),
                    "use a relative path without '..'",
                ));
            }
        }
        ds.clone().finish()?;
        Ok((c, ds))
    }
}

pub fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        let b = bytes[i];
        if quote.is_some() {
            if Some(b) == quote && (i == 0 || bytes[i - 1] != b'\\') {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            return &line[..i];
        }
    }
    line
}

fn balanced_quotes(line: &str) -> bool {
    let mut quote = None;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if quote.is_some() && ch == '\\' {
            escaped = true;
            continue;
        }
        if Some(ch) == quote {
            quote = None;
        } else if quote.is_none() && (ch == '\'' || ch == '"') {
            quote = Some(ch);
        }
    }
    quote.is_none()
}

fn unquote(s: &str) -> String {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].to_owned()
    } else {
        s.to_owned()
    }
}

fn split_list(s: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut quote = None;
    let mut start = 0;
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quote.is_some() && ch == '\\' {
            escaped = true;
            continue;
        }
        if Some(ch) == quote {
            quote = None;
        } else if quote.is_none() && (ch == '\'' || ch == '"') {
            quote = Some(ch);
        } else if quote.is_none() && ch == ',' {
            let item = s[start..i].trim();
            if !item.is_empty() {
                values.push(unquote(item));
            }
            start = i + ch.len_utf8();
        }
    }
    let item = s[start..].trim();
    if !item.is_empty() {
        values.push(unquote(item));
    }
    values
}

fn valid_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn did_you_mean(key: &str, candidates: Vec<&str>) -> Option<String> {
    let mut best = None;
    let mut best_dist = usize::MAX;
    for cand in candidates {
        let dist = edit_distance(key, cand);
        if dist < best_dist {
            best_dist = dist;
            best = Some(cand.to_owned());
        }
    }
    if best_dist <= 2 {
        best
    } else {
        None
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        dp[i][0] = i;
    }
    for j in 0..=b.len() {
        dp[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
            }
        }
    }
    dp[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_comments() {
        let (c, d) = Config::parse(Path::new("maple.config"), DEFAULT_CONFIG).unwrap();
        assert!(!d.has_errors());
        assert_eq!(c.mode, Mode::Debug);
    }
}