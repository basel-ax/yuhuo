/// A match found in a comment — the first run of consecutive allowed symbols.
#[derive(Debug, Clone, PartialEq)]
pub struct CommentMatch {
    /// The matched symbol character.
    pub symbol: char,
    /// Length of the consecutive run.
    pub run_length: u32,
}

/// Processes a comment to find the first run of consecutive allowed symbols.
///
/// Scans the comment character by character. Returns the first run where the
/// same allowed symbol appears at least `threshold` times consecutively.
/// If multiple runs exist in the comment, only the first is returned.
///
/// # Examples
///
/// ```
/// let m = process_comment("hello!! world", "?!", 2);
/// assert_eq!(m, Some(CommentMatch { symbol: '!', run_length: 2 }));
///
/// // Single chars don't trigger
/// let m = process_comment("hello!", "?!", 2);
/// assert_eq!(m, None);
///
/// // Only first match is returned
/// let m = process_comment("!! hello ??", "?!", 2);
/// assert_eq!(m, Some(CommentMatch { symbol: '!', run_length: 2 }));
///
/// // Non-allowed chars are ignored
/// let m = process_comment("aa", "?!", 2);
/// assert_eq!(m, None);
/// ```
pub fn process_comment(comment: &str, allowed: &str, threshold: u32) -> Option<CommentMatch> {
    let allowed_chars: Vec<char> = allowed.chars().collect();
    let comment_chars: Vec<char> = comment.chars().collect();
    let n = comment_chars.len();

    if n == 0 || threshold == 0 {
        return None;
    }

    let mut i = 0;
    while i < n {
        let c = comment_chars[i];

        if !allowed_chars.contains(&c) {
            i += 1;
            continue;
        }

        // Start of a potential run — count consecutive `c` chars.
        let run_start = i;
        while i < n && comment_chars[i] == c {
            i += 1;
        }
        let run_length = (i - run_start) as u32;

        if run_length >= threshold {
            return Some(CommentMatch { symbol: c, run_length });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_exclamation_triggers() {
        let m = process_comment("hello!! world", "?!", 2);
        assert_eq!(m, Some(CommentMatch { symbol: '!', run_length: 2 }));
    }

    #[test]
    fn single_exclamation_does_not_trigger() {
        let m = process_comment("hello!", "?!", 2);
        assert_eq!(m, None);
    }

    #[test]
    fn first_match_only() {
        let m = process_comment("!! hello ??", "?!", 2);
        assert_eq!(m, Some(CommentMatch { symbol: '!', run_length: 2 }));
    }

    #[test]
    fn non_allowed_chars_ignored() {
        let m = process_comment("aa", "?!", 2);
        assert_eq!(m, None);
    }

    #[test]
    fn threshold_3_requires_triple() {
        let m = process_comment("aa", "a", 3);
        assert_eq!(m, None);
        let m = process_comment("aaa", "a", 3);
        assert_eq!(m, Some(CommentMatch { symbol: 'a', run_length: 3 }));
    }

    #[test]
    fn multiple_runs_same_char() {
        let m = process_comment("aabbaa", "ab", 2);
        assert_eq!(m, Some(CommentMatch { symbol: 'a', run_length: 2 }));
    }

    #[test]
    fn empty_comment() {
        assert_eq!(process_comment("", "a", 2), None);
    }

    #[test]
    fn threshold_zero() {
        assert_eq!(process_comment("test", "a", 0), None);
    }

    #[test]
    fn unicode_symbols() {
        let m = process_comment("test🔥🔥test", "🔥", 2);
        assert_eq!(m, Some(CommentMatch { symbol: '🔥', run_length: 2 }));
    }
}
