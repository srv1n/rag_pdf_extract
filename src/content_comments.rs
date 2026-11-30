//! Content streams with comments.
//!
//! lopdf 0.42 stops reading a content stream at a comment followed by a blank line
//! (`%...\n\nq`): `Content::decode` returns only the operators before the comment and no
//! error, so the page reads as empty. Canon scanner software writes
//! `% CANON_PFINF_TYPE0_TEXTON` between the page image and its invisible OCR text, and 159
//! India Code State Acts read as empty text that way. A comment counts as one white-space
//! character (PDF 32000-1, 7.2.3), so it is replaced by a space before decoding.

use lopdf::content::{Content, Operation};
use std::borrow::Cow;

pub(crate) fn decode(bytes: &[u8]) -> lopdf::Result<Content<Vec<Operation>>> {
    Content::decode(&without_comments(bytes))
}

fn is_white(c: u8) -> bool {
    b" \t\n\r\0\x0C".contains(&c)
}

fn without_comments(bytes: &[u8]) -> Cow<'_, [u8]> {
    if !bytes.contains(&b'%') {
        return Cow::Borrowed(bytes);
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut depth = 0usize; // nesting of a literal string, where % is text
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if depth > 0 {
            out.push(c);
            match c {
                b'\\' if i + 1 < bytes.len() => {
                    out.push(bytes[i + 1]);
                    i += 1;
                }
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            i += 1;
            continue;
        }
        match c {
            b'(' => {
                depth = 1;
                out.push(c);
            }
            b'%' => {
                while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
                    i += 1;
                }
                out.push(b' ');
                continue;
            }
            // Inline image data is binary and may hold any byte: keep the rest as it is.
            b'I' if bytes.get(i + 1) == Some(&b'D')
                && (i == 0 || is_white(bytes[i - 1]))
                && bytes.get(i + 2).is_none_or(|b| is_white(*b)) =>
            {
                out.extend_from_slice(&bytes[i..]);
                return Cow::Owned(out);
            }
            _ => out.push(c),
        }
        i += 1;
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operators(bytes: &[u8]) -> Vec<String> {
        decode(bytes).unwrap().operations.into_iter().map(|o| o.operator).collect()
    }

    #[test]
    fn comment_before_a_blank_line_keeps_the_rest_of_the_page() {
        let page = b"q\n\n% CANON_PFINF_TYPE0_TEXTON\n\nq\n1 0 0 1 0 0 cm\nQ\nBT\n3 Tr\n/F3 8.5 Tf\n<3232> Tj\nET\nQ\n";
        assert_eq!(Content::decode(page).unwrap().operations.len(), 1, "lopdf alone stops at the comment");
        assert_eq!(operators(page), ["q", "q", "cm", "Q", "BT", "Tr", "Tf", "Tj", "ET", "Q"]);
    }

    #[test]
    fn percent_inside_a_string_is_text() {
        let page = b"BT (50% (of) \\) it) Tj ET % note\n";
        let ops = decode(page).unwrap().operations;
        assert_eq!(ops.len(), 3);
        assert_eq!(ops[1].operands[0].as_str().unwrap(), b"50% (of) ) it");
    }
}
