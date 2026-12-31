//! Questions that take an answer (`jef pr`): a line of text with a default, and yes/no with a
//! default. The caller checks for a terminal first; these only read and write.

use std::io::{self, BufRead, Write};

use crate::error::Result;

/// Ask `question` on the terminal; an empty answer gives `default`.
pub fn text(question: &str, default: &str) -> Result<String> {
    crate::ui::progress::suspend(|| {
        text_with(
            question,
            default,
            &mut io::stdin().lock(),
            &mut io::stdout(),
        )
    })
}

/// [`text`] with explicit input and output. Shows `question [default]: ` (no brackets when
/// the default is empty). End of input counts as an empty answer.
pub fn text_with(
    question: &str,
    default: &str,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<String> {
    if default.is_empty() {
        write!(output, "{question}: ")?;
    } else {
        write!(output, "{question} [{default}]: ")?;
    }
    output.flush()?;
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    let answer = answer.trim();
    Ok(if answer.is_empty() {
        default.to_string()
    } else {
        answer.to_string()
    })
}

/// Ask a yes/no `question` on the terminal; an empty answer gives `default`.
pub fn yes_no(question: &str, default: bool) -> Result<bool> {
    crate::ui::progress::suspend(|| {
        yes_no_with(
            question,
            default,
            &mut io::stdin().lock(),
            &mut io::stdout(),
        )
    })
}

/// [`yes_no`] with explicit input and output: `question [Y/n] ` or `question [y/N] `.
/// y/yes and n/no in any case; anything else asks again, end of input gives the default.
pub fn yes_no_with(
    question: &str,
    default: bool,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<bool> {
    let hint = if default { "[Y/n]" } else { "[y/N]" };
    loop {
        write!(output, "{question} {hint} ")?;
        output.flush()?;
        let mut answer = String::new();
        if input.read_line(&mut answer)? == 0 {
            return Ok(default);
        }
        match answer.trim().to_ascii_lowercase().as_str() {
            "" => return Ok(default),
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => writeln!(output, "Please answer y or n.")?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_answer(input: &str, default: &str) -> (String, String) {
        let mut out = Vec::new();
        let answer = text_with("Title", default, &mut input.as_bytes(), &mut out).unwrap();
        (answer, String::from_utf8(out).unwrap())
    }

    #[test]
    fn text_uses_the_default_on_enter() {
        assert_eq!(
            text_answer("\n", "Add login"),
            ("Add login".to_string(), "Title [Add login]: ".to_string())
        );
        assert_eq!(text_answer("", "x").0, "x");
    }

    #[test]
    fn text_takes_the_answer_trimmed() {
        assert_eq!(text_answer("  Fix it \n", "x").0, "Fix it");
        assert_eq!(text_answer("a\n", "").1, "Title: ");
    }

    fn yes_no_answer(input: &str, default: bool) -> (bool, String) {
        let mut out = Vec::new();
        let answer = yes_no_with("Draft?", default, &mut input.as_bytes(), &mut out).unwrap();
        (answer, String::from_utf8(out).unwrap())
    }

    #[test]
    fn yes_no_defaults_and_answers() {
        assert_eq!(
            yes_no_answer("\n", true),
            (true, "Draft? [Y/n] ".to_string())
        );
        assert!(!yes_no_answer("\n", false).0);
        assert!(yes_no_answer("YES\n", false).0);
        assert!(!yes_no_answer("n\n", true).0);
        assert!(yes_no_answer("", true).0);
    }

    #[test]
    fn yes_no_asks_again_on_anything_else() {
        let (answer, out) = yes_no_answer("maybe\ny\n", false);
        assert!(answer);
        assert_eq!(out, "Draft? [y/N] Please answer y or n.\nDraft? [y/N] ");
    }
}
