//! chopblock — one markdown chop per day.
//!
//! The model is the interface, the file is the state, and this binary is the
//! round-trip. `chop print` puts today's chop and its update protocol where a
//! chat model can read it; `chop take` accepts the model's reply, verifies that
//! nothing was lost in translation, and writes it with history behind it.
//!
//! Everything else — roll, lint, stats, pack — is the mechanical work a model
//! should not be trusted with, or that needs the whole block rather than a day.

use chopblock::{board, history, lint, pack, packet, roll, stats};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "chop",
    author,
    version,
    about = "🔪 ChopBlock — a daily work record with a grammar.",
    long_about = "One markdown file per day, ordered by priority, every number measured, \
every slip written down — and readable by a model, so you never type an item into a form.\n\n\
Run `chop` bare to see today's board. Run `chop print --copy`, say \"update my list\" to any \
chat model, and bring the reply back with `chop take`."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Section directory (default: current directory)
    #[arg(long, global = true, default_value = ".")]
    pub path: String,

    /// A date to show instead of the latest (bare `chop` only)
    pub date: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Put today's chop and its update protocol on the clipboard
    ///
    /// This is the front door. Say "update my list" to any chat model, paste,
    /// and bring the reply back with `chop take`. `--context N` adds N earlier
    /// days as read-only indexes so slips and aging are in view without paying
    /// for their detail; `--bare` omits the wrapper for a Project that already
    /// holds the instructions.
    Print {
        /// Date to print (default: the latest chop)
        date: Option<String>,

        /// Send to the system clipboard instead of stdout
        #[arg(long, short = 'c')]
        copy: bool,

        /// Include N earlier chops as read-only context (index only)
        #[arg(long, value_name = "N")]
        context: Option<usize>,

        /// What to ask the model for: update | roll
        #[arg(long, default_value = "update")]
        mode: String,

        /// Emit the chop alone, without the packet wrapper
        #[arg(long)]
        bare: bool,
    },

    /// Accept a model's updated chop: verify, diff, write, keep history
    ///
    /// Reads the clipboard by default. Refuses on any Error — a silent drop, a
    /// changed date, a vanished Detail section, a parse failure — and writes
    /// nothing, so a bad reply can never overwrite a good record. No flag
    /// overrides an Error; fix the text and take again.
    Take {
        /// Read the reply from a file instead of the clipboard
        #[arg(long)]
        file: Option<String>,

        /// Read the reply from stdin instead of the clipboard
        #[arg(long)]
        stdin: bool,

        /// Append ~HH:MM to items closed by this update (local time)
        #[arg(long)]
        stamp: bool,

        /// Print the full line diff, including Detail
        #[arg(long)]
        diff: bool,

        /// Silence warnings (never overrides an Error)
        #[arg(long)]
        force: bool,
    },

    /// Show the take trail for a date, from .chop/history/
    Log {
        date: Option<String>,
    },

    /// Restore a chop from before the last `take`
    Undo {
        date: Option<String>,
    },

    /// Create an empty chop for a date
    New {
        #[arg(long)]
        date: Option<String>,
    },

    /// Roll the latest chop forward into a new day
    ///
    /// Closed items leave, open items are inherited, and any urgent item that
    /// wasn't closed is tagged #slipped — the slip is information. Detail is
    /// carried under a marker for you to rewrite or delete. Section order is
    /// carried, not reconsidered: reordering is your first act of the day.
    Roll {
        #[arg(long)]
        date: Option<String>,

        /// Don't carry the previous Detail
        #[arg(long)]
        no_detail: bool,

        /// Print instead of writing
        #[arg(long)]
        stdout: bool,

        /// Overwrite an existing chop for that date
        #[arg(long)]
        force: bool,
    },

    /// Check chops against the spec
    ///
    /// Errors are things a reader or a model would misread the record over: a
    /// silent drop, a date that doesn't match the filename, two items with the
    /// same head. Warnings keep the record honest. Hints are taste.
    Lint {
        /// Block files or a block directory
        paths: Vec<String>,
    },

    /// Throughput, slip rate, and the aging table
    Stats,

    /// Bundle a window of chops for a model
    ///
    /// One file with an index and token estimates, so a week fits in a context
    /// window. `--copy` sends it to the clipboard; `--prompt` prepends one of
    /// the shipped prompts, which makes the weekly audit a single command.
    Pack {
        #[arg(long)]
        days: Option<usize>,

        #[arg(long)]
        since: Option<String>,

        #[arg(long)]
        out: Option<String>,

        #[arg(long, short = 'c')]
        copy: bool,

        /// Prepend a shipped prompt: update | audit | brief
        #[arg(long, value_name = "NAME")]
        prompt: Option<String>,
    },

    /// Print one of the shipped prompts (update, audit, brief)
    Prompt {
        name: String,
    },
}

fn main() {
    // Bare `chop` shows the board, the way bare `ygg` lists the directory.
    // `chop --help` still prints help because it has an argument.
    if std::env::args().len() == 1 {
        std::process::exit(board::run(".", None));
    }

    let cli = Cli::parse();

    let code = match cli.command {
        None => board::run(&cli.path, cli.date.as_deref()),

        Some(Commands::Print {
            date,
            copy,
            context,
            mode,
            bare,
        }) => packet::print::run(&cli.path, date.as_deref(), copy, context, &mode, bare),

        Some(Commands::Take {
            file,
            stdin,
            stamp,
            diff,
            force,
        }) => packet::take::run(&cli.path, file.as_deref(), stdin, stamp, diff, force),

        Some(Commands::Log { date }) => history::log(&cli.path, date.as_deref()),
        Some(Commands::Undo { date }) => history::undo(&cli.path, date.as_deref()),
        Some(Commands::New { date }) => roll::run::new(&cli.path, date.as_deref()),

        Some(Commands::Roll {
            date,
            no_detail,
            stdout,
            force,
        }) => roll::run::roll(&cli.path, date.as_deref(), no_detail, stdout, force),

        Some(Commands::Lint { paths }) => lint::run::run(&cli.path, &paths),
        Some(Commands::Stats) => stats::run::run(&cli.path),

        Some(Commands::Pack {
            days,
            since,
            out,
            copy,
            prompt,
        }) => pack::run::run(
            &cli.path,
            days,
            since.as_deref(),
            out.as_deref(),
            copy,
            prompt.as_deref(),
        ),

        Some(Commands::Prompt { name }) => pack::run::prompt(&name),
    };

    std::process::exit(code);
}
