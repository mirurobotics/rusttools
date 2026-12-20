// standard crates
use std::path::Path;

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, Diagnostic, Input};

// external crates
use syn::spanned::Spanned;
use syn::visit::Visit;

const NAME: &str = "docrestate";
const HINT: &str = "say what it does or remove it";
const MIN_STEM_CHARS: usize = 4;
const FILLER_WORDS: [&str; 29] = [
    "a",
    "an",
    "the",
    "this",
    "that",
    "it",
    "its",
    "is",
    "are",
    "be",
    "new",
    "returns",
    "creates",
    "constructs",
    "makes",
    "builds",
    "type",
    "struct",
    "enum",
    "trait",
    "fn",
    "function",
    "method",
    "value",
    "instance",
    "object",
    "given",
    "for",
    "of",
];

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let mut visitor = DocVisitor {
        path: input.path,
        lines: input.source.lines().collect(),
        diagnostics: Vec::new(),
    };
    visitor.visit_file(input.ast);
    visitor.diagnostics
}

struct DocVisitor<'a> {
    path: &'a Path,
    lines: Vec<&'a str>,
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for DocVisitor<'_> {
    fn visit_item(&mut self, node: &'ast syn::Item) {
        match node {
            syn::Item::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Enum(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::Item::Mod(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Static(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Struct(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Trait(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Type(item) => self.check_doc(&item.attrs, &item.ident),
            syn::Item::Union(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        match node {
            syn::ImplItem::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::ImplItem::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::ImplItem::Type(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_impl_item(self, node);
    }

    fn visit_trait_item(&mut self, node: &'ast syn::TraitItem) {
        match node {
            syn::TraitItem::Const(item) => self.check_doc(&item.attrs, &item.ident),
            syn::TraitItem::Fn(item) => self.check_doc(&item.attrs, &item.sig.ident),
            syn::TraitItem::Type(item) => self.check_doc(&item.attrs, &item.ident),
            _ => {}
        }
        syn::visit::visit_trait_item(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        if let Some(ident) = &node.ident {
            self.check_doc(&node.attrs, ident);
        }
        syn::visit::visit_field(self, node);
    }

    fn visit_variant(&mut self, node: &'ast syn::Variant) {
        self.check_doc(&node.attrs, &node.ident);
        syn::visit::visit_variant(self, node);
    }

    fn visit_block(&mut self, _node: &'ast syn::Block) {}
}

impl DocVisitor<'_> {
    fn check_doc(&mut self, attrs: &[syn::Attribute], ident: &syn::Ident) {
        let Some(first) = attrs.iter().find(|attr| doc_text(attr).is_some()) else {
            return;
        };
        let name = ident.to_string();
        let text: Vec<String> = attrs.iter().filter_map(doc_text).collect();
        if name == "_" || !restates(&name, &text.join("\n")) {
            return;
        }
        let line = first.span().start().line;
        if is_allowed_on_line_or_previous(&self.lines, line, NAME) {
            return;
        }
        self.diagnostics.push(Diagnostic {
            file: self.path.to_path_buf(),
            line,
            kind: NAME,
            message: format!("doc comment for `{name}` only restates its name; {HINT}"),
        });
    }
}

fn doc_text(attr: &syn::Attribute) -> Option<String> {
    let syn::Meta::NameValue(meta) = &attr.meta else {
        return None;
    };
    if !meta.path.is_ident("doc") {
        return None;
    }
    match &meta.value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn restates(name: &str, text: &str) -> bool {
    let lowered = prose(text).to_lowercase();
    if has_symbols(&lowered) {
        return false;
    }
    let words: Vec<&str> = lowered
        .split(|symbol: char| !is_word_char(symbol))
        .filter(|word| !word.is_empty())
        .collect();
    let mut name_words = split_name(name);
    name_words.push(name.to_lowercase());
    let is_name_word = |word: &&str| matches_any(word, &name_words);
    let is_known_word = |word: &&str| is_filler(word) || is_name_word(word);
    words.iter().all(is_known_word) && words.iter().any(is_name_word)
}

fn prose(comment: &str) -> String {
    let lines: Vec<&str> = comment
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            trimmed.strip_prefix('*').unwrap_or(trimmed)
        })
        .collect();
    lines.join(" ")
}

fn has_symbols(sentence: &str) -> bool {
    if sentence.contains(['"', '`']) || has_single_quoted(sentence) {
        return true;
    }
    sentence
        .split_whitespace()
        .map(|token| token.trim_matches(['.', ',', ';', ':', '!', '?']))
        .any(|bare| !bare.is_empty() && !bare.chars().any(is_word_char))
}

fn has_single_quoted(sentence: &str) -> bool {
    let chars: Vec<char> = sentence.chars().collect();
    chars.iter().enumerate().any(|(index, symbol)| {
        *symbol == '\''
            && (index == 0 || !is_word_char(chars[index - 1]))
            && chars[index + 1..]
                .iter()
                .position(|next| *next == '\'')
                .is_some_and(|end| end > 0)
    })
}

fn is_word_char(symbol: char) -> bool {
    symbol.is_alphanumeric() || symbol == '_'
}

fn split_name(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut words = Vec::new();
    let mut start = 0;
    for index in 1..=chars.len() {
        if index < chars.len() && !is_boundary(&chars, index) {
            continue;
        }
        let word: String = chars[start..index].iter().collect();
        let word = word.trim_matches('_');
        if !word.is_empty() {
            words.push(word.to_lowercase());
        }
        start = index;
    }
    words
}

fn is_boundary(chars: &[char], index: usize) -> bool {
    let previous = chars[index - 1];
    let current = chars[index];
    if current == '_'
        || previous == '_'
        || (previous.is_lowercase() && current.is_uppercase())
        || previous.is_numeric() != current.is_numeric()
    {
        return true;
    }
    previous.is_uppercase()
        && current.is_uppercase()
        && chars.get(index + 1).is_some_and(|next| next.is_lowercase())
        && !is_plural_s(chars, index + 1)
}

fn is_plural_s(chars: &[char], index: usize) -> bool {
    let next = chars.get(index + 1);
    chars[index] == 's' && next.is_none_or(|letter| !letter.is_lowercase())
}

fn is_filler(word: &str) -> bool {
    FILLER_WORDS.contains(&word)
}

fn matches_any(word: &str, name_words: &[String]) -> bool {
    name_words
        .iter()
        .any(|name_word| inflects(word, name_word) || inflects(name_word, word))
}

fn inflects(word: &str, base_word: &str) -> bool {
    let suffix = word.strip_prefix(base_word);
    if suffix.is_some_and(|rest| takes_short_suffix(base_word, rest)) {
        return true;
    }
    if base_word.chars().count() < MIN_STEM_CHARS {
        return false;
    }
    if matches!(suffix, Some("ed" | "ing")) {
        return true;
    }
    if base_word
        .strip_suffix('e')
        .is_some_and(|stem| word == format!("{stem}ing"))
    {
        return true;
    }
    base_word
        .strip_suffix('y')
        .is_some_and(|stem| word == format!("{stem}ies") || word == format!("{stem}ied"))
}

fn takes_short_suffix(base_word: &str, suffix: &str) -> bool {
    match suffix {
        "" | "s" => true,
        "es" => {
            base_word.ends_with(['s', 'x', 'z'])
                || base_word.ends_with("ch")
                || base_word.ends_with("sh")
        }
        "d" => base_word.ends_with('e'),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
