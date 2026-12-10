use std::io::{IsTerminal, Write};

const RED: &str = "\x1b[31m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const CLEAR_LINE: &str = "\r\x1b[K";

/// Everything that is not the candidate list goes to standard error through
/// here. Colour and the progress line appear only on a terminal.
pub struct Report {
    terminal: bool,
    color: bool,
}

impl Report {
    pub fn new() -> Self {
        let terminal = std::io::stderr().is_terminal();
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
        Report {
            terminal,
            color: terminal && !no_color,
        }
    }

    pub fn error(&self, message: &str) {
        self.line(RED, message);
    }

    pub fn note(&self, message: &str) {
        self.line("", message);
    }

    pub fn summary(&self, message: &str) {
        self.line(BOLD, message);
    }

    pub fn hint(&self, message: &str) {
        self.clear_progress();
        eprintln!("  {message}");
    }

    /// Replaces the progress line. The next message of any kind erases it.
    pub fn progress(&self, message: &str) {
        if self.terminal {
            let mut stderr = std::io::stderr().lock();
            let _ = write!(stderr, "{CLEAR_LINE}fclean: {message}");
            let _ = stderr.flush();
        }
    }

    pub fn clear_progress(&self) {
        if self.terminal {
            eprint!("{CLEAR_LINE}");
        }
    }

    fn line(&self, style: &str, message: &str) {
        self.clear_progress();
        if self.color && !style.is_empty() {
            eprintln!("{style}fclean:{RESET} {message}");
        } else {
            eprintln!("fclean: {message}");
        }
    }
}
