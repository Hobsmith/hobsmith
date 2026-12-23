//! Hobsmith was called Sysmith until 23 December 2026 (ADR-SMT-050). Commits and finished work items of that time keep
//! their words; what the code looks for in them is read as if it had the new name.

/// An old text with today's name in the trailers of a commit and the lines that say where a work item came from.
pub fn now(text: &str) -> String {
    text.replace("Sysmith-", "Hobsmith-").replace("Sysmith's", "Hobsmith's")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_result_of_the_old_name_still_counts() {
        assert!(crate::drive::review_passed("PI-X-1: did it\n\nSysmith-Item: PI-X-1\nSysmith-Review: pass\n"));
        assert!(super::now("Written by Sysmith's task `x`").starts_with(crate::task::MARKER));
    }
}
