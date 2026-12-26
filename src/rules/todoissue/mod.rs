// internal crates
use crate::rules::{
    comments::{comments, is_continuation, is_suppressed, Comment, CommentShape, DocKind},
    Diagnostic, Input,
};

pub const NAME: &str = "todoissue";
const MARKERS: [&str; 2] = ["TODO", "FIXME"];
const MESSAGE: &str = "comment must include an issue link (an http or https URL)";

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let line_comments: Vec<Comment> = comments(input.source)
        .into_iter()
        .filter(is_whole_line_comment)
        .collect();
    line_comments
        .chunk_by(|above, below| above.doc == below.doc && is_continuation(above, below))
        .filter(|group| !is_suppressed(group, NAME))
        .flat_map(unlinked_markers)
        .map(|(line, marker)| Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("{marker} {MESSAGE}"),
        })
        .collect()
}

fn is_whole_line_comment(comment: &Comment) -> bool {
    matches!(comment.shape, CommentShape::Line) && comment.is_own_line
}

fn unlinked_markers(group: &[Comment]) -> Vec<(usize, &'static str)> {
    let mut unlinked = Vec::new();
    let mut open = None;
    for comment in group {
        let body = match comment.doc {
            DocKind::Plain => comment.body().trim_start_matches('/'),
            DocKind::Outer | DocKind::Inner => comment.body(),
        };
        let text = body.trim_start_matches(is_bullet_or_space);
        let marker = todo_marker(text);
        if text.is_empty() || marker.is_some() {
            unlinked.extend(open.take());
            open = marker.map(|marker| (comment.start.line, marker));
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
        .filter_map(|(start, scheme)| lower.get(start + scheme.len()..))
        .any(has_host)
}

fn has_host(after_http: &str) -> bool {
    let after_scheme = after_http.strip_prefix('s').unwrap_or(after_http);
    let Some(host) = after_scheme.strip_prefix("://") else {
        return false;
    };
    let mut labels = host
        .split(|character: char| !is_host_char(character))
        .take(1)
        .flat_map(|name| name.split('.'))
        .map(str::is_empty);
    labels.next() == Some(false) && labels.next() == Some(false)
}

fn is_host_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
}

#[cfg(test)]
mod tests;
