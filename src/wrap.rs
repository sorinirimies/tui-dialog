use unicode_width::UnicodeWidthStr;

/// Word-wraps `text` to lines at most `width` columns wide. `\n` starts a new line,
/// words longer than `width` are split, and a line never starts or ends with the
/// spaces a break swallowed. `width == 0` gives no lines. A single character wider
/// than `width` (e.g. a wide glyph in one column) stays on a line of its own.
///
/// ```
/// assert_eq!(tui_dialog::wrap_text("hello big world", 9), ["hello big", "world"]);
/// assert_eq!(tui_dialog::wrap_text("a\n\nb", 5), ["a", "", "b"]);
/// ```
#[must_use]
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for para in text.split('\n') {
        wrap_paragraph(para, width, &mut out);
    }
    out
}

fn wrap_paragraph(para: &str, width: usize, out: &mut Vec<String>) {
    let mut line = String::new();
    let mut line_w = 0;
    let mut any = false;
    for word in para.split_whitespace() {
        any = true;
        let w = word.width();
        if line_w > 0 && line_w + 1 + w <= width {
            line.push(' ');
            line.push_str(word);
            line_w += 1 + w;
            continue;
        }
        if line_w > 0 {
            out.push(std::mem::take(&mut line));
            line_w = 0;
        }
        if w <= width {
            line.push_str(word);
            line_w = w;
            continue;
        }
        // Longer than a line: split by characters, measuring the string (not the sum
        // of char widths: joiners and combining marks change it).
        for c in word.chars() {
            let before = line.len();
            line.push(c);
            if line.width() > width && before > 0 {
                line.truncate(before);
                out.push(std::mem::take(&mut line));
                line.push(c);
            }
        }
        line_w = line.width();
    }
    if !any {
        out.push(String::new());
    } else {
        out.push(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_on_words() {
        assert_eq!(wrap_text("one two three", 7), ["one two", "three"]);
    }

    #[test]
    fn splits_long_words() {
        assert_eq!(wrap_text("abcdefgh", 3), ["abc", "def", "gh"]);
    }

    #[test]
    fn keeps_blank_lines_and_collapses_spaces() {
        assert_eq!(wrap_text("a   b\n\nc", 10), ["a b", "", "c"]);
    }

    #[test]
    fn joiners_do_not_break_the_width() {
        for w in 1..6 {
            for l in wrap_text("a\u{200d}\u{1f468}\u{200d}\u{1f469}bc\u{301}def", w) {
                assert!(l.width() <= w || l.chars().count() == 1, "{l:?} > {w}");
            }
        }
    }

    #[test]
    fn zero_width_is_empty() {
        assert!(wrap_text("abc", 0).is_empty());
    }

    #[test]
    fn counts_columns_not_chars() {
        // Each CJK glyph is two columns wide.
        assert_eq!(wrap_text("日本語", 4), ["日本", "語"]);
    }
}
