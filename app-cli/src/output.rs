#![expect(
    clippy::print_stdout,
    reason = "the single place where the CLI prints results"
)]

use f75_device::auto::Status;
use f75_device::{Found, Link, Outcome};
use f75_protocol::{ConfigBlock, Connection, Mode};

pub fn line(text: &str) {
    println!("{text}");
}

pub fn list(found: &[Found]) {
    if found.is_empty() {
        line("no AULA F75 interfaces found");
    }
    for f in found {
        println!("{:?}", f.link);
    }
}

fn mode_name(mode: Option<Mode>, raw: u8) -> String {
    match mode {
        Some(Mode::Windows) => "Windows".into(),
        Some(Mode::Mac) => "Mac".into(),
        Some(Mode::Android) => "Android".into(),
        None => format!("unknown ({raw:#04x})"),
    }
}

pub fn status(link: Link, block: &ConfigBlock) {
    let connection = match block.connection() {
        Connection::Wired => "cable".to_string(),
        Connection::Receiver => "2.4G receiver".to_string(),
        Connection::Bluetooth => "Bluetooth".to_string(),
        Connection::Unknown(v) => format!("unknown ({v:#04x})"),
    };
    println!("mode:       {}", mode_name(block.mode(), block.mode_byte()));
    println!("connection: {connection} (opened via {link:?})");
}

pub fn outcome(link: Link, outcome: Outcome) {
    outcome_line(link, outcome);
}

fn outcome_line(link: Link, outcome: Outcome) {
    match outcome {
        Outcome::AlreadySet(m) => println!("already in {m:?} mode ({link:?}); nothing written"),
        Outcome::Changed { from, to } => println!("{from:?} -> {to:?} ({link:?}), verified"),
        Outcome::WouldChange { from, to } => println!("would switch {from:?} -> {to:?} ({link:?})"),
    }
}

pub fn auto_status(status: &Status) {
    match status {
        Status::Applied { link, outcome } => outcome_line(*link, *outcome),
        Status::Retrying { link, error } => {
            println!("{link:?}: not answering yet ({error}); retrying");
        }
        Status::GaveUp { link, error } => println!("{link:?}: gave up ({error})"),
        Status::Disconnected(link) => println!("{link:?}: disconnected"),
        Status::Observed { link, mode } => println!("{link:?}: mode {mode:?}"),
        Status::Unreachable(error) => println!("no keyboard answered ({error})"),
    }
}
