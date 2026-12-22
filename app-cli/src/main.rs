//! `f75morph` command-line interface.

mod output;

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use f75_device::auto::{self, AutoConfig, Control};
use f75_device::hotplug;
use f75_device::{Link, Outcome, Transport, find, open, set_mode};
use f75_protocol::Mode;
use hidapi::HidApi;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "f75morph",
    version,
    about = "Unofficial AULA F75 Win/Mac/Android mode tool"
)]
struct Cli {
    /// Connection to use; by default the first one found (cable, receiver, Bluetooth).
    #[arg(long, global = true)]
    link: Option<LinkArg>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List connected F75 interfaces.
    List,
    /// Show the current mode and connection.
    Get,
    /// Switch the keyboard mode.
    Set {
        mode: ModeArg,
        /// Read and report what would change without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Save the 128-byte settings block to a file.
    Backup { file: PathBuf },
    /// Keep running and apply MODE every time the keyboard connects to this computer.
    Watch { mode: ModeArg },
}

#[derive(Clone, Copy, ValueEnum)]
enum LinkArg {
    Receiver,
    Bluetooth,
    Wired,
}

#[derive(Clone, Copy, ValueEnum)]
enum ModeArg {
    Win,
    Mac,
    Android,
}

impl From<LinkArg> for Link {
    fn from(arg: LinkArg) -> Self {
        match arg {
            LinkArg::Receiver => Self::Receiver,
            LinkArg::Bluetooth => Self::Bluetooth,
            LinkArg::Wired => Self::Wired,
        }
    }
}

impl From<ModeArg> for Mode {
    fn from(arg: ModeArg) -> Self {
        match arg {
            ModeArg::Win => Self::Windows,
            ModeArg::Mac => Self::Mac,
            ModeArg::Android => Self::Android,
        }
    }
}

const LINK_PREFERENCE: [Link; 3] = [Link::Wired, Link::Receiver, Link::Bluetooth];

fn connect(api: &HidApi, link: Option<LinkArg>) -> Result<(Link, Box<dyn Transport>)> {
    let candidates: Vec<Link> = match link {
        Some(l) => vec![l.into()],
        None => LINK_PREFERENCE.to_vec(),
    };
    let present: Vec<Link> = find(api).into_iter().map(|f| f.link).collect();
    for l in candidates.into_iter().filter(|l| present.contains(l)) {
        if let Ok(t) = open(api, l) {
            return Ok((l, t));
        }
    }
    bail!(
        "no AULA F75 found (looked for {:?})",
        link.map(Link::from)
            .map_or_else(|| LINK_PREFERENCE.to_vec(), |l| vec![l])
    )
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    let cli = Cli::parse();
    let api = HidApi::new().context("cannot initialise HID access")?;

    match cli.command {
        Command::List => output::list(&find(&api)),
        Command::Get => {
            let (link, mut t) = connect(&api, cli.link)?;
            let chunk = t.read_mode_chunk().context("reading settings")?;
            output::status(link, &chunk);
        }
        Command::Set { mode, dry_run } => {
            let (link, mut t) = connect(&api, cli.link)?;
            let outcome = set_mode(&mut t, mode.into(), dry_run).context("switching mode")?;
            output::outcome(link, outcome);
            if matches!(outcome, Outcome::WouldChange { .. }) {
                output::line("dry run: nothing written");
            }
        }
        Command::Backup { file } => {
            let (link, mut t) = connect(&api, cli.link)?;
            let block = t.read_block().context("reading settings")?;
            fs::write(&file, block.as_bytes())
                .with_context(|| format!("writing {}", file.display()))?;
            output::line(&format!(
                "saved settings from {link:?} to {}",
                file.display()
            ));
        }
        Command::Watch { mode } => {
            let (tx, rx) = mpsc::channel();
            let _watcher = hotplug::watch(move |e| {
                let _ = tx.send(Control::Device(e));
            })
            .context("starting device watcher")?;
            output::line(&format!(
                "watching; target mode {:?} (Ctrl+C to stop)",
                Mode::from(mode)
            ));
            auto::run(AutoConfig::for_target(mode.into()), &rx, |s| {
                output::auto_status(&s);
            });
        }
    }
    Ok(())
}
