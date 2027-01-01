//! `grep_lite`: the library half of the project-01 command-line tool.
//!
//! The command-line layer (`main.rs`) only parses arguments and prints; everything
//! that can be tested without a terminal lives here:
//!
//! * [`search`] finds matching lines in a piece of text,
//! * [`count`] counts lines, words and bytes (like `wc`),
//! * [`read_file`] reads a file and turns failures into a typed [`Error`],
//! * [`Cli`] describes the command line (clap derives the parser from it),
//! * [`run`] executes a parsed command and writes to any [`Write`].

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};

/// Everything that can go wrong inside the library. `thiserror` writes the
/// `Display` and `Error` implementations from the `#[error(...)]` attributes.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file could not be read; keeps the path so the message says *which* file. The
    /// OS reason stays in `source`; error reporters (anyhow's `{:#}`) append it.
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// An empty pattern would match every line, which is almost never intended.
    #[error("the search pattern must not be empty")]
    EmptyPattern,
    /// Writing the result (for example to a closed pipe) failed. `#[from]` also makes the
    /// OS reason the `source`, so the message doesn't repeat it.
    #[error("cannot write output")]
    Output(#[from] io::Error),
}

/// The command line: `grep_lite grep ...` or `grep_lite wc ...`.
#[derive(Debug, Parser)]
#[command(name = "grep_lite", version, about = "A tiny grep and word counter")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// The two sub-commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the lines that contain PATTERN
    Grep(GrepArgs),
    /// Count lines, words and bytes
    Wc(WcArgs),
}

/// Arguments of `grep`.
#[derive(Debug, Args)]
pub struct GrepArgs {
    /// Text to look for (plain substring, not a regular expression)
    pub pattern: String,
    /// Files to search
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
    /// Ignore upper/lower case
    #[arg(short, long)]
    pub ignore_case: bool,
    /// Print the line number before each line
    #[arg(short = 'n', long)]
    pub line_numbers: bool,
    /// Print only the number of matching lines per file
    #[arg(short, long)]
    pub count: bool,
    /// Select the lines that do NOT match
    #[arg(short = 'v', long)]
    pub invert: bool,
}

/// Arguments of `wc`.
#[derive(Debug, Args)]
pub struct WcArgs {
    /// Files to count
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
}

/// How [`search`] decides which lines to keep.
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchOptions {
    pub ignore_case: bool,
    pub invert: bool,
}

/// One selected line: its 1-based number and its text (without the newline).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match<'a> {
    pub line_no: usize,
    pub text: &'a str,
}

/// Lines, words and bytes of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

/// Returns the lines of `text` that contain `pattern` (or, with `invert`, those that
/// do not). The returned [`Match`]es borrow from `text`, so nothing is copied.
pub fn search<'a>(text: &'a str, pattern: &str, opts: SearchOptions) -> Vec<Match<'a>> {
    let needle = if opts.ignore_case {
        pattern.to_lowercase()
    } else {
        pattern.to_string()
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            let hit = if opts.ignore_case {
                line.to_lowercase().contains(&needle)
            } else {
                line.contains(&needle)
            };
            hit != opts.invert
        })
        .map(|(i, line)| Match {
            line_no: i + 1,
            text: line,
        })
        .collect()
}

/// Counts lines, whitespace-separated words and bytes, like `wc`.
pub fn count(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        bytes: text.len(),
    }
}

/// Reads a whole file as UTF-8 text.
pub fn read_file(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// Runs a parsed command, writing results to `out`. Returns the process exit code:
/// `0` when `grep` found something (or `wc` ran), `1` when `grep` found nothing.
/// Errors (missing file, empty pattern) are returned, and `main` turns them into code 2.
pub fn run<W: Write>(cli: &Cli, out: &mut W) -> Result<u8, Error> {
    match &cli.command {
        Command::Grep(args) => run_grep(args, out),
        Command::Wc(args) => run_wc(args, out),
    }
}

fn run_grep<W: Write>(args: &GrepArgs, out: &mut W) -> Result<u8, Error> {
    if args.pattern.is_empty() {
        return Err(Error::EmptyPattern);
    }
    let opts = SearchOptions {
        ignore_case: args.ignore_case,
        invert: args.invert,
    };
    let many = args.files.len() > 1;
    let mut found = false;
    for path in &args.files {
        let text = read_file(path)?;
        let matches = search(&text, &args.pattern, opts);
        found |= !matches.is_empty();
        let prefix = if many {
            format!("{}:", path.display())
        } else {
            String::new()
        };
        if args.count {
            writeln!(out, "{prefix}{}", matches.len())?;
            continue;
        }
        for m in matches {
            let mut line = prefix.clone();
            if args.line_numbers {
                write!(line, "{}:", m.line_no).expect("writing to a String cannot fail");
            }
            writeln!(out, "{line}{}", m.text)?;
        }
    }
    Ok(if found { 0 } else { 1 })
}

fn run_wc<W: Write>(args: &WcArgs, out: &mut W) -> Result<u8, Error> {
    let mut total = Counts::default();
    for path in &args.files {
        let c = count(&read_file(path)?);
        writeln!(
            out,
            "{:>7} {:>7} {:>7} {}",
            c.lines,
            c.words,
            c.bytes,
            path.display()
        )?;
        total.lines += c.lines;
        total.words += c.words;
        total.bytes += c.bytes;
    }
    if args.files.len() > 1 {
        writeln!(
            out,
            "{:>7} {:>7} {:>7} total",
            total.lines, total.words, total.bytes
        )?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Rust is fast\npython is friendly\nRUST and Python\n";

    #[test]
    fn finds_plain_substring_with_line_numbers() {
        let m = search(TEXT, "is", SearchOptions::default());
        let nums: Vec<usize> = m.iter().map(|m| m.line_no).collect();
        assert_eq!(nums, [1, 2]);
        assert_eq!(m[0].text, "Rust is fast");
    }

    #[test]
    fn ignore_case_matches_all_spellings() {
        let opts = SearchOptions {
            ignore_case: true,
            invert: false,
        };
        assert_eq!(search(TEXT, "rust", opts).len(), 2);
        assert_eq!(search(TEXT, "Rust", SearchOptions::default()).len(), 1);
    }

    #[test]
    fn invert_selects_the_other_lines() {
        let opts = SearchOptions {
            ignore_case: false,
            invert: true,
        };
        let m = search(TEXT, "is", opts);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].line_no, 3);
    }

    #[test]
    fn count_matches_wc() {
        let c = count("one two\nthree\n");
        assert_eq!(
            c,
            Counts {
                lines: 2,
                words: 3,
                bytes: 14
            }
        );
        assert_eq!(count(""), Counts::default());
    }

    #[test]
    fn count_handles_missing_final_newline_and_unicode() {
        let c = count("héllo wörld");
        assert_eq!((c.lines, c.words, c.bytes), (1, 2, 13));
    }

    #[test]
    fn missing_file_error_names_the_path() {
        let err = read_file(Path::new("definitely/not/here.txt")).unwrap_err();
        assert!(err.to_string().contains("definitely/not/here.txt"));
    }

    #[test]
    fn error_report_names_the_cause_once() {
        let err = Error::from(io::Error::other("disk full"));
        let report = format!("{:#}", anyhow::Error::from(err)); // what `main` prints
        assert_eq!(report, "cannot write output: disk full");
    }

    #[test]
    fn cli_parses_flags() {
        let cli = Cli::try_parse_from(["grep_lite", "grep", "-i", "-n", "foo", "a.txt"]).unwrap();
        let Command::Grep(args) = cli.command else {
            panic!("expected grep");
        };
        assert!(args.ignore_case && args.line_numbers && !args.count);
        assert_eq!(args.pattern, "foo");
    }

    #[test]
    fn cli_rejects_missing_files() {
        assert!(Cli::try_parse_from(["grep_lite", "grep", "foo"]).is_err());
    }
}
