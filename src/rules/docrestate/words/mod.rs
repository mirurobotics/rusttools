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

pub fn restates(name: &str, text: &str) -> bool {
    let lowered = prose(text).to_lowercase();
    if has_symbols(&lowered) {
        return false;
    }
    let words: Vec<&str> = lowered
        .split(|character: char| !is_word_char(character))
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
    chars.iter().enumerate().any(|(index, character)| {
        *character == '\''
            && (index == 0 || !is_word_char(chars[index - 1]))
            && chars[index + 1..]
                .iter()
                .position(|next| *next == '\'')
                .is_some_and(|end| end > 0)
    })
}

fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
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
