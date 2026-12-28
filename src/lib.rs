//! Zero-dependency parser for Cuneiform Digital Library Initiative (CDLI)
//! ASCII Transliteration Format (ATF) corpora.
//!
//! The parser produces clean Sumerian transliterations for language-model
//! training and Sumerian–English pairs from `#tr.en:` translation lines.

use std::io::{self, BufRead, Write};

/// Number of records written by [`parse_atf`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ParseStats {
    pub monolingual_lines: usize,
    pub parallel_pairs: usize,
}

/// Parses an ATF stream into monolingual and parallel output streams.
///
/// A translation is paired with the most recent transliteration in the current
/// tablet. Tablet boundaries clear that pending transliteration.
pub fn parse_atf<R, M, P>(
    reader: R,
    mono_out: &mut M,
    parallel_out: &mut P,
) -> io::Result<ParseStats>
where
    R: BufRead,
    M: Write,
    P: Write,
{
    let mut current_sumerian: Option<String> = None;
    let mut stats = ParseStats::default();

    for line_result in reader.lines() {
        let raw = line_result?;
        let line = raw.trim();

        if line.is_empty() {
            continue;
        }

        // Tablet ID boundary (for example, "&P100001 = ...").
        if line.starts_with('&') {
            current_sumerian = None;
            continue;
        }

        // Structural and metadata headers do not contain transliterations.
        if line.starts_with('@') || line.starts_with('$') || line.starts_with("#atf:") {
            continue;
        }

        if let Some(rest) = line.strip_prefix("#tr.en:") {
            if let Some(sumerian) = current_sumerian.take() {
                let english = collapse_whitespace(rest.trim());
                if !english.is_empty() && sumerian.len() > 1 {
                    writeln!(parallel_out, "{sumerian}\t{english}")?;
                    stats.parallel_pairs += 1;
                }
            }
            continue;
        }

        if let Some(body) = strip_line_number(line) {
            let cleaned = clean_transliteration(body);
            if !cleaned.is_empty() {
                writeln!(mono_out, "{cleaned}")?;
                stats.monolingual_lines += 1;
                current_sumerian = Some(cleaned);
            }
        }
    }

    Ok(stats)
}

/// Strips a leading ATF line number such as `"1. "` or `"12'. "`.
fn strip_line_number(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }

    if i < bytes.len() && bytes[i] == b'\'' {
        i += 1;
    }

    if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_whitespace() {
        i += 2;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        Some(&s[i..])
    } else {
        None
    }
}

/// Removes common ATF editorial marks and collapses whitespace.
fn clean_transliteration(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut previous_was_space = true;

    for ch in s.chars() {
        match ch {
            '[' | ']' | '#' | '!' | '?' | '<' | '>' => continue,
            c if c.is_whitespace() => {
                if !previous_was_space {
                    out.push(' ');
                    previous_was_space = true;
                }
            }
            c => {
                out.push(c);
                previous_was_space = false;
            }
        }
    }

    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_supported_line_numbers() {
        assert_eq!(strip_line_number("1. 1(disz) sila4"), Some("1(disz) sila4"));
        assert_eq!(strip_line_number("12'.   mu-DU"), Some("mu-DU"));
        assert_eq!(strip_line_number("1.mu-DU"), None);
        assert_eq!(strip_line_number("mu-DU"), None);
    }

    #[test]
    fn cleans_editorial_marks_and_whitespace() {
        assert_eq!(clean_transliteration("  mu-[DU]#  <ba?>  "), "mu-DU ba");
        assert_eq!(collapse_whitespace("  one   two\nthree "), "one two three");
    }
}
