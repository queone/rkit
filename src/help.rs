//! Shared help header and section headings for every rkit utility.
//!
//! Every utility's help starts with the same four lines: the name and
//! version, a one-line description, the repository URL without its scheme,
//! and a blank line. The URL comes from `repository` in `Cargo.toml`, which
//! the build also compares with line three.

use crate::color::{ColorMode, GRAY5, WHITE10};

/// Bold white, for the utility name on line one.
const BOLD_WHITE: &str = "1;38;5;231";
/// Dark gray, for the URL on line three.
const DARK_GRAY: &str = "38;5;240";

/// Returns the repository URL from `Cargo.toml`, without its scheme or a
/// trailing slash.
pub(crate) fn url() -> &'static str {
    let repository = env!("CARGO_PKG_REPOSITORY");
    let bare = match repository.split_once("://") {
        Some((_, rest)) => rest,
        None => repository,
    };
    bare.trim_end_matches('/')
}

/// Returns the four header lines of a utility's help, ending with the blank
/// line that precedes the `Usage` heading.
pub(crate) fn header(color: ColorMode, name: &str, version: &str, description: &str) -> String {
    format!(
        "{} v{version}\n{}\n{}\n\n",
        color.paint(BOLD_WHITE, name),
        color.paint(GRAY5, description),
        color.paint(DARK_GRAY, url()),
    )
}

/// Returns a section heading, such as `Usage` or `Options`.
pub(crate) fn heading(color: ColorMode, text: &str) -> String {
    color.paint(WHITE10, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_drops_scheme() {
        assert_eq!(url(), "github.com/queone/rkit");
    }

    #[test]
    fn plain_header_has_four_exact_lines() {
        let text = header(
            ColorMode::new(false),
            "tree",
            "1.4.1",
            "Directory tree printer",
        );
        assert_eq!(
            text,
            "tree v1.4.1\nDirectory tree printer\ngithub.com/queone/rkit\n\n"
        );
        assert!(!text.contains('\x1b'));
    }

    #[test]
    fn color_header_paints_each_line() {
        let text = header(
            ColorMode::new(true),
            "tree",
            "1.4.1",
            "Directory tree printer",
        );
        assert_eq!(
            text,
            "\x1b[1;38;5;231mtree\x1b[0m v1.4.1\n\
             \x1b[38;5;245mDirectory tree printer\x1b[0m\n\
             \x1b[38;5;240mgithub.com/queone/rkit\x1b[0m\n\n"
        );
    }

    #[test]
    fn heading_is_plain_without_color() {
        assert_eq!(heading(ColorMode::new(false), "Usage"), "Usage");
        assert_eq!(
            heading(ColorMode::new(true), "Usage"),
            "\x1b[38;5;15mUsage\x1b[0m"
        );
    }
}
