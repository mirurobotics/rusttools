// internal crates
use crate::rules::{has_allow_marker, Diagnostic, Input};

const NAME: &str = "todoissue";
const MARKERS: [&str; 2] = ["TODO", "FIXME"];
const MESSAGE: &str = "comment must include an issue link (an http or https URL)";

#[derive(PartialEq)]
enum CommentStyle {
    Line,
    OuterDoc,
    InnerDoc,
}

struct Comment<'a> {
    line: usize,
    style: CommentStyle,
    text: &'a str,
}

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let comments: Vec<Comment> = input
        .source
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let (style, text) = parse_comment(line)?;
            Some(Comment {
                line: index + 1,
                style,
                text,
            })
        })
        .collect();
    comments
        .chunk_by(|a, b| a.style == b.style && a.line + 1 == b.line)
        .filter(|group| !is_suppressed(group))
        .flat_map(unlinked_markers)
        .map(|(line, marker)| Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("{marker} {MESSAGE}"),
        })
        .collect()
}

fn parse_comment(line: &str) -> Option<(CommentStyle, &str)> {
    let body = line.trim_start().strip_prefix("//")?;
    if let Some(text) = body.strip_prefix('!') {
        return Some((CommentStyle::InnerDoc, text));
    }
    match body.strip_prefix('/') {
        Some(text) if !text.starts_with('/') => Some((CommentStyle::OuterDoc, text)),
        _ => Some((CommentStyle::Line, body.trim_start_matches('/'))),
    }
}

fn is_suppressed(group: &[Comment]) -> bool {
    group
        .iter()
        .any(|comment| has_allow_marker(comment.text, NAME))
}

fn unlinked_markers(group: &[Comment]) -> Vec<(usize, &'static str)> {
    let mut unlinked = Vec::new();
    let mut open = None;
    for comment in group {
        let text = comment.text.trim_start_matches(is_bullet_or_space);
        let marker = todo_marker(text);
        if text.is_empty() || marker.is_some() {
            unlinked.extend(open.take());
            open = marker.map(|marker| (comment.line, marker));
        }
        if has_link(text) {
            open = None;
        }
    }
    unlinked.extend(open);
    unlinked
}

fn is_bullet_or_space(character: char) -> bool {
    matches!(character, '*' | '-') || character.is_whitespace()
}

fn todo_marker(text: &str) -> Option<&'static str> {
    MARKERS
        .into_iter()
        .find(|marker| text.strip_prefix(marker).is_some_and(is_marker_end))
}

fn is_marker_end(suffix: &str) -> bool {
    suffix
        .chars()
        .next()
        .is_none_or(|character| matches!(character, ':' | '(') || character.is_whitespace())
}

fn has_link(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower
        .match_indices("http")
        .any(|(start, _)| has_host(&lower[start + 4..]))
}

fn has_host(after_http: &str) -> bool {
    let after_scheme = after_http.strip_prefix('s').unwrap_or(after_http);
    let Some(host) = after_scheme.strip_prefix("://") else {
        return false;
    };
    let end = host
        .find(|character: char| !is_host_char(character))
        .unwrap_or(host.len());
    let mut labels = host[..end].split('.').map(str::is_empty);
    labels.next() == Some(false) && labels.next() == Some(false)
}

fn is_host_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
}

#[cfg(test)]
mod tests;
