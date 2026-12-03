//! Restore the terminal state when the process is terminated by a signal.
//!
//! The guards in `main` handle normal exits and panics, but not termination by a signal such as
//! `SIGTERM`: in that case no destructors are run, and the terminal is left with the cursor
//! hidden, raw mode enabled and the alternate screen active.

/// Install handlers for the common termination signals. When one of them is received, restore the
/// terminal and exit.
#[cfg(unix)]
pub fn install_cleanup_handlers() {
    use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
    use signal_hook::iterator::Signals;

    let mut signals = match Signals::new([SIGHUP, SIGINT, SIGQUIT, SIGTERM]) {
        Ok(signals) => signals,
        // If the handlers can't be installed, keep the default behavior.
        Err(_) => return,
    };

    std::thread::spawn(move || {
        for signal in signals.forever() {
            restore_terminal();
            // Re-raise the signal with the default handler so that the exit status is reported as
            // termination by that signal. Fall back to the conventional exit code if that fails.
            let _ = signal_hook::low_level::emulate_default_handler(signal);
            std::process::exit(128 + signal);
        }
    });
}

#[cfg(not(unix))]
pub fn install_cleanup_handlers() {}

/// Undo the terminal modifications done by `main`.
#[cfg(unix)]
fn restore_terminal() {
    use crossterm::event::DisableMouseCapture;
    use crossterm::{cursor, execute, terminal};

    // Errors are ignored: we are about to exit and can't do anything about them.
    let _ = terminal::disable_raw_mode();
    let _ = execute!(
        std::io::stderr(),
        DisableMouseCapture,
        cursor::Show,
        terminal::LeaveAlternateScreen
    );
}
