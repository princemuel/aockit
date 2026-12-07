//! The command-line interface: every command, flag and argument of `aoc`.
//! # Conventions
//!
//! * **Global options** ([`GlobalOpts`]) are accepted before or after the
//!   subcommand. Commands whose synopsis repeats a global option (for example
//!   `show --part` or `countdown --year`) use that same global option rather
//!   than a second, competing flag. Positionals that name a year have their own
//!   argument ids so they never shadow the global `--year`.
//! * **`--lang`** is one global, repeatable flag. Every command except `init`
//!   accepts it once, as the profile for this invocation; `init` reads the
//!   whole list as the presets to add (`init --lang rust --lang python`).
//!   Rejecting a repeated `--lang` elsewhere is the command's job (see
//!   [`GlobalOpts::lang_profile`]).
//! * **Targets** (`2024/5.2`, `today`, ...) are kept as raw text.
//! * Values that may legitimately start with `-` (answers such as `-5`) accept
//!   hyphen values.
//!
//! # Examples
//!
//! ```
//! use aoc::cli::{Cli, Command};
//! use clap::Parser;
//!
//! let cli = Cli::try_parse_from(["aoc", "run", "2024/5.2", "--time", "-v"]).unwrap();
//! assert_eq!(cli.global.verbose, 1);
//! match cli.command {
//!     Command::Run(run) => {
//!         assert_eq!(run.target.target.as_deref(), Some("2024/5.2"));
//!         assert!(run.time);
//!     }
//!     other => panic!("unexpected command: {other:?}"),
//! }
//! ```

use std::path::PathBuf;

use clap::builder::FalseyValueParser;
use clap::{ArgAction, ArgGroup, Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use secrecy::SecretString;

use crate::output::style::ColorChoice;

/// `aoc`: a language-agnostic Advent of Code companion.
#[derive(Parser, Debug)]
#[command(
    name = "aoc",
    version,
    about = "Language-agnostic Advent of Code companion: fetch, scaffold, run, test, bench and submit",
    long_about = None,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Options accepted by every command.
    #[command(flatten)]
    pub global: GlobalOpts,
    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// The global options of spec §3.1, accepted before or after the command.
#[derive(Clone, Debug, Default, Args)]
#[command(next_help_heading = "Global options")]
pub struct GlobalOpts {
    /// Override the year of the target (4 digits, or `all`)
    #[arg(short = 'y', long, global = true, value_name = "YEAR")]
    pub year: Option<String>,

    /// Override the day(s) of the target (`5`, `1-12`, `1,3`, `all`, `today`,
    /// `latest`)
    #[arg(short = 'd', long, global = true, value_name = "DAY")]
    pub day: Option<String>,

    /// Override the part(s) of the target (`1`, `2`, `1,2` or `both`)
    #[arg(short = 'p', long, global = true, value_name = "PART")]
    pub part: Option<String>,

    /// Language profile to use (repeat to list presets for `init`)
    #[arg(
        short = 'l',
        long,
        global = true,
        env = "AOC_LANG",
        value_name = "PROFILE",
        action = ArgAction::Append
    )]
    pub lang: Vec<String>,

    /// Account whose session and history to use
    #[arg(long, global = true, env = "AOC_ACCOUNT", value_name = "NAME")]
    pub account: Option<String>,

    /// Run as if started in this directory
    #[arg(short = 'C', long = "dir", global = true, env = "AOC_DIR", value_name = "PATH")]
    pub dir: Option<PathBuf>,

    /// Use this project config file instead of discovering aoc.toml
    #[arg(long, global = true, env = "AOC_CONFIG", value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Print machine-readable JSON on stdout
    #[arg(long, global = true)]
    pub json: bool,

    /// Print errors only
    #[arg(short = 'q', long, global = true, conflicts_with = "verbose")]
    pub quiet: bool,

    /// Print more detail (-v decisions, -vv HTTP and spawned commands)
    #[arg(short = 'v', long, global = true, action = ArgAction::Count)]
    pub verbose: u8,

    /// When to use colour
    #[arg(long, global = true, value_enum, value_name = "WHEN")]
    pub color: Option<ColorChoice>,

    /// Same as --color never
    #[arg(long, global = true, conflicts_with = "color")]
    pub no_color: bool,

    /// Use ASCII glyphs instead of Unicode
    #[arg(long, global = true)]
    pub ascii: bool,

    /// Never use a pager
    #[arg(long, global = true)]
    pub no_pager: bool,

    /// Never touch the network; commands that need it exit 9
    #[arg(
        long,
        global = true,
        env = "AOC_OFFLINE",
        value_parser = FalseyValueParser::new()
    )]
    pub offline: bool,

    /// Show what would happen without changing anything
    #[arg(short = 'n', long, global = true)]
    pub dry_run: bool,

    /// Answer yes to confirmation prompts
    #[arg(short = 'Y', long, global = true)]
    pub yes: bool,
}

impl GlobalOpts {
    /// The profile named by `--lang` / `AOC_LANG`: the last one given.
    ///
    /// Commands other than `init` treat more than one `--lang` as a usage
    /// error and check `lang.len()` themselves; this accessor is for the
    /// common single-profile case.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::cli::Cli;
    /// use clap::Parser;
    ///
    /// let cli = Cli::try_parse_from(["aoc", "-l", "rust", "doctor"]).unwrap();
    /// assert_eq!(cli.global.lang_profile(), Some("rust"));
    ///
    /// let cli = Cli::try_parse_from(["aoc", "doctor"]).unwrap();
    /// assert_eq!(cli.global.lang_profile(), None);
    /// ```
    pub fn lang_profile(&self) -> Option<&str> { self.lang.last().map(String::as_str) }
}

/// Every `aoc` command (spec Appendix A).
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Create a workspace: aoc.toml, templates and the state database
    Init(InitArgs),
    /// Manage the `AoC` session cookie
    Auth {
        /// The auth action.
        #[command(subcommand)]
        action: AuthAction,
    },
    /// Manage language profiles
    Lang {
        /// The lang action.
        #[command(subcommand)]
        action: LangAction,
    },
    /// Read and change configuration
    Config(ConfigArgs),
    /// Run read-only health checks
    Doctor,
    /// Download inputs and puzzle text
    Fetch(FetchArgs),
    /// Show the cached puzzle text
    Show(ShowArgs),
    /// Open a page in the browser
    Open(OpenArgs),
    /// Manage example inputs and expected answers
    Examples(ExamplesArgs),
    /// Scaffold solution files from a template
    New(NewArgs),
    /// Start the day: wait for unlock, scaffold, fetch and show
    Start(StartArgs),
    /// Run a solution
    Run(RunArgs),
    /// Test a solution against its examples
    Test(TestArgs),
    /// Benchmark a solution
    Bench(BenchArgs),
    /// Re-run test or run whenever files change
    Watch(WatchArgs),
    /// Run the profile's clean command
    Clean(CleanArgs),
    /// Submit an answer
    Submit(SubmitArgs),
    /// Show accepted answers and the attempt log
    Answers(AnswersArgs),
    /// Show or wait out the submission cooldown
    Cooldown(CooldownArgs),
    /// Show progress from local state
    Status(StatusArgs),
    /// Reconcile local state with the site
    Sync(SyncArgs),
    /// Show statistics from local state
    Stats(StatsArgs),
    /// Re-run solutions and compare with accepted answers
    Verify(VerifyArgs),
    /// Show the time until the next unlock
    Countdown,
    /// Show or manage private leaderboards
    Leaderboard(LeaderboardArgs),
    /// Inspect or clear caches
    Cache {
        /// The cache action.
        #[command(subcommand)]
        action: CacheAction,
    },
    /// Build a shareable write-up of a year
    Archive(ArchiveArgs),
    /// Export, import and maintain the state database
    State {
        /// The state action.
        #[command(subcommand)]
        action: StateAction,
    },
    /// Print a shell completion script
    Completions(CompletionsArgs),
    /// Print a roff man page
    #[cfg(feature = "man")]
    Man,
    /// Print version information
    Version,
}

/// The optional positional `TARGET` shared by puzzle-scoped commands.
#[derive(Clone, Debug, Default, Args)]
pub struct TargetArg {
    /// Puzzle target, such as `2024/5.2`, `5`, `today` or `latest`
    #[arg(value_name = "TARGET")]
    pub target: Option<String>,
}

/// The optional positional `[YEAR | all]` of year-scoped commands.
#[derive(Clone, Debug, Default, Args)]
pub struct YearArg {
    /// A year such as 2024, or `all`
    #[arg(id = "year_selector", value_name = "YEAR|all")]
    pub year: Option<String>,
}

/// Directory layout presets for `aoc init`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Layout {
    /// `{year}/day{day:02}/{lang}/`
    ByYear,
    /// `{lang}/{year}/day{day:02}/`
    ByLang,
    /// single files: `{year}/day{day:02}.{ext}`
    Flat,
}

/// Arguments of `aoc init` (the presets to add are the global, repeatable
/// `--lang`).
#[derive(Args, Clone, Debug)]
pub struct InitArgs {
    /// Workspace directory (default: the current directory; created if missing)
    #[arg(value_name = "DIR")]
    pub dir: Option<PathBuf>,
    /// Directory layout preset
    #[arg(long, value_enum, value_name = "PRESET")]
    pub layout: Option<Layout>,
    /// Value for `[aoc].contact`, sent in the User-Agent
    #[arg(long, value_name = "TEXT")]
    pub contact: Option<String>,
    /// Always write .gitignore entries
    #[arg(long)]
    pub git: bool,
    /// Overwrite an existing aoc.toml (the old one is kept as aoc.toml.bak)
    #[arg(long)]
    pub force: bool,
}

/// Actions of `aoc auth`.
#[derive(Subcommand, Debug)]
pub enum AuthAction {
    /// Store and validate a session cookie
    Login(LoginArgs),
    /// Show whether the stored session is valid
    Status,
    /// Delete the stored session
    Logout,
    /// List configured account names
    List,
}

/// Browsers a session cookie can be imported from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Browser {
    /// Mozilla Firefox (Chromium-family import is planned for v1.1).
    Firefox,
}

/// Arguments of `aoc auth login` (at most one source may be given).
#[derive(Args, Debug, Default)]
#[group(multiple = false)]
pub struct LoginArgs {
    /// The session cookie value (visible in the process list; prefer --stdin)
    #[arg(
        long,
        value_name = "VALUE",
        value_parser = |s: &str| Ok::<_, !>(SecretString::from(s))
    )]
    pub session: Option<SecretString>,
    /// Read the session cookie value from standard input
    #[arg(long)]
    pub stdin: bool,
    /// Import the cookie from a browser profile
    #[arg(long, value_enum, value_name = "BROWSER")]
    pub from_browser: Option<Browser>,
}

/// Actions of `aoc lang`.
#[derive(Subcommand, Debug)]
pub enum LangAction {
    /// List profiles and whether their check command succeeds
    List,
    /// Print a profile
    Show {
        /// Profile name
        #[arg(value_name = "NAME")]
        name: String,
        /// Substitute placeholders for the resolved target
        #[arg(long)]
        resolved: bool,
    },
    /// Add a profile from a preset or a file
    Add {
        /// Profile name
        #[arg(value_name = "NAME")]
        name: String,
        /// Built-in preset to copy
        #[arg(long, value_name = "PRESET", conflicts_with = "from")]
        preset: Option<String>,
        /// TOML file containing the profile table
        #[arg(long, value_name = "FILE")]
        from: Option<PathBuf>,
    },
    /// Open aoc.toml in $EDITOR
    Edit {
        /// Profile name
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// Remove a profile (solution directories are never touched)
    Remove {
        /// Profile name
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// Validate a profile and run its check command
    Check {
        /// Profile name (default: all profiles)
        #[arg(value_name = "NAME")]
        name: Option<String>,
    },
}

/// Arguments of `aoc config`.
#[derive(Args, Debug)]
pub struct ConfigArgs {
    /// Operate on the user config file
    #[arg(long, global = true, conflicts_with = "project")]
    pub user: bool,
    /// Operate on the project config file (aoc.toml)
    #[arg(long, global = true)]
    pub project: bool,
    /// The config action.
    #[command(subcommand)]
    pub action: ConfigAction,
}

/// Actions of `aoc config`.
#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Print one value
    Get {
        /// Dotted key, such as `aoc.throttle_ms`
        #[arg(value_name = "KEY")]
        key: String,
    },
    /// Set a value (parsed as TOML and validated)
    Set {
        /// Dotted key, such as `aoc.throttle_ms`
        #[arg(value_name = "KEY")]
        key: String,
        /// New value, as TOML
        #[arg(value_name = "VALUE", allow_hyphen_values = true)]
        value: String,
    },
    /// Remove a key
    Unset {
        /// Dotted key
        #[arg(value_name = "KEY")]
        key: String,
    },
    /// List all values
    List {
        /// Show effective values and the layer each came from
        #[arg(long)]
        resolved: bool,
    },
    /// Open the config file in $EDITOR
    Edit,
    /// Print the config file path
    Path,
    /// Upgrade an older schema value in place (keeps a .bak)
    Migrate,
}

/// What `aoc fetch` should download.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum FetchWhat {
    /// The puzzle input.
    Input,
    /// The puzzle text.
    Puzzle,
    /// Examples extracted from the puzzle text.
    Examples,
    /// Everything above.
    All,
}

/// Stored format of puzzle text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum PuzzleFormat {
    /// Markdown (default).
    #[default]
    Md,
    /// The raw HTML.
    Html,
    /// Plain text.
    Txt,
}

/// Arguments of `aoc fetch`.
#[derive(Args, Clone, Debug)]
pub struct FetchArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Comma-separated artifacts to download
    #[arg(long, value_enum, value_delimiter = ',', default_values_t = [FetchWhat::All], value_name = "LIST")]
    pub what: Vec<FetchWhat>,
    /// Re-download even when cached (inputs too)
    #[arg(long)]
    pub refresh: bool,
    /// Stored format of the puzzle text
    #[arg(long, value_enum, default_value_t = PuzzleFormat::Md, value_name = "FORMAT")]
    pub format: PuzzleFormat,
}

/// Arguments of `aoc show` (the part comes from the global `--part`).
#[derive(Args, Clone, Debug)]
pub struct ShowArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Print the stored text without styling
    #[arg(long)]
    pub raw: bool,
    /// Append the stored examples
    #[arg(long)]
    pub examples: bool,
    /// Page the output
    #[arg(long)]
    pub pager: bool,
}

/// Arguments of `aoc open` (at most one page flag).
#[derive(Args, Clone, Debug)]
#[command(group(ArgGroup::new("page").args(["puzzle", "input", "leaderboard", "stats"]).multiple(false)))]
#[expect(
    clippy::struct_excessive_bools,
    reason = "CLI flags; mutual exclusivity enforced by ArgGroup"
)]
pub struct OpenArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Open the puzzle page (default)
    #[arg(long)]
    pub puzzle: bool,
    /// Open the input page
    #[arg(long)]
    pub input: bool,
    /// Open the year's leaderboard
    #[arg(long)]
    pub leaderboard: bool,
    /// Open the personal statistics page
    #[arg(long)]
    pub stats: bool,
    /// Print the URL instead of launching a browser
    #[arg(long)]
    pub print: bool,
}

/// Arguments of `aoc examples` (the target precedes the action).
#[derive(Args, Debug)]
pub struct ExamplesArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// The examples action.
    #[command(subcommand)]
    pub action: ExamplesAction,
}

/// Actions of `aoc examples` (the part comes from the global `--part`).
#[derive(Subcommand, Debug)]
pub enum ExamplesAction {
    /// List stored examples
    List,
    /// Print one example
    Show {
        /// Example number
        #[arg(value_name = "N")]
        n: u32,
    },
    /// Add a manual example
    Add {
        /// Expected answer
        #[arg(long, value_name = "ANSWER", allow_hyphen_values = true)]
        expect: String,
        /// Read the example input from this file
        #[arg(long, value_name = "FILE", conflicts_with = "stdin")]
        input: Option<PathBuf>,
        /// Pass `-` to read the example input from standard input
        #[arg(value_name = "-", value_parser = ["-"])]
        stdin: Option<String>,
    },
    /// Open an example's files in $EDITOR
    Edit {
        /// Example number
        #[arg(value_name = "N")]
        n: u32,
    },
    /// Remove an example
    Remove {
        /// Example number
        #[arg(value_name = "N")]
        n: u32,
    },
    /// Re-run example extraction on the puzzle text
    Extract {
        /// Replace extracted examples whose files are untouched
        #[arg(long)]
        retry: bool,
        /// Choose inputs and answers interactively
        #[arg(long)]
        pick: bool,
    },
}

/// Arguments of `aoc new` (the profile comes from the global `--lang`).
#[derive(Args, Clone, Debug)]
pub struct NewArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Template name within the profile
    #[arg(long, value_name = "NAME")]
    pub template: Option<String>,
    /// Fetch the puzzle first so the title is filled in
    #[arg(long)]
    pub fetch: bool,
    /// Overwrite existing files
    #[arg(long)]
    pub force: bool,
    /// Open the main file in $EDITOR
    #[arg(long)]
    pub open: bool,
}

/// Arguments of `aoc start` (the profile comes from the global `--lang`).
#[derive(Args, Clone, Debug)]
pub struct StartArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Sleep until the unlock instant, then continue
    #[arg(long)]
    pub wait: bool,
    /// Open the main file in $EDITOR
    #[arg(long)]
    pub editor: bool,
    /// Do not print the puzzle after fetching
    #[arg(long)]
    pub no_show: bool,
    /// Ring the terminal bell at unlock
    #[arg(long)]
    pub bell: bool,
    /// Longest time to wait (default 72 hours)
    #[arg(long, value_name = "DURATION")]
    pub max_wait: Option<String>,
}

/// Arguments of `aoc run`.
#[derive(Args, Clone, Debug)]
pub struct RunArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Input source: `real`, `example`, a file path, or `-` for stdin
    #[arg(short = 'i', long, value_name = "SRC")]
    pub input: Option<String>,
    /// Example number for --input example
    #[arg(long, value_name = "N")]
    pub example: Option<u32>,
    /// Print wall time per part
    #[arg(long)]
    pub time: bool,
    /// Skip the build step
    #[arg(long)]
    pub no_build: bool,
    /// Per-part wall-clock limit in seconds
    #[arg(long, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// Extra arguments appended to the profile's run command
    #[arg(last = true, value_name = "ARGS")]
    pub extra: Vec<String>,
}

/// Arguments of `aoc test`.
#[derive(Args, Clone, Debug)]
pub struct TestArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Run only this example number
    #[arg(long, value_name = "N")]
    pub example: Option<u32>,
    /// Same as `aoc watch --cmd test`
    #[arg(long)]
    pub watch: bool,
    /// Stop at the first failure
    #[arg(long)]
    pub fail_fast: bool,
    /// Number of examples to run in parallel
    #[arg(long, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub jobs: u32,
    /// Fail when a part has no examples
    #[arg(long)]
    pub strict: bool,
    /// Per-example wall-clock limit in seconds
    #[arg(long, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// Skip the build step
    #[arg(long)]
    pub no_build: bool,
}

/// Export formats of `aoc bench --export`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// Comma-separated values.
    Csv,
    /// JSON.
    Json,
}

/// Arguments of `aoc bench`.
#[derive(Args, Clone, Debug)]
pub struct BenchArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Timed runs (default from the profile)
    #[arg(long, value_name = "N")]
    pub runs: Option<u32>,
    /// Untimed warm-up runs (default from the profile)
    #[arg(long, value_name = "N")]
    pub warmup: Option<u32>,
    /// Input to time: `real` or a file path
    #[arg(long, value_name = "SRC")]
    pub input: Option<String>,
    /// Label stored with the bench
    #[arg(long, value_name = "TEXT")]
    pub label: Option<String>,
    /// Compare with an earlier bench: git revision, label or bench id
    #[arg(long, value_name = "REF")]
    pub compare: Option<String>,
    /// Bench every language that has a solution and print them side by side
    #[arg(long)]
    pub compare_langs: bool,
    /// Write the raw samples in these formats (comma-separated)
    #[arg(long, value_enum, value_delimiter = ',', value_name = "LIST")]
    pub export: Vec<ExportFormat>,
    /// Per-run wall-clock limit in seconds
    #[arg(long, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// Skip the build step
    #[arg(long)]
    pub no_build: bool,
}

/// What `aoc watch` re-runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum WatchCommand {
    /// Run the examples (default).
    #[default]
    Test,
    /// Run on the chosen input.
    Run,
}

/// Arguments of `aoc watch`.
#[derive(Args, Clone, Debug)]
pub struct WatchArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// What to run on each change
    #[arg(long = "cmd", value_enum, default_value_t = WatchCommand::Test, value_name = "COMMAND")]
    pub command: WatchCommand,
    /// Run only this example number
    #[arg(long, value_name = "N")]
    pub example: Option<u32>,
    /// Quiet period after the last change, in milliseconds (default 200)
    #[arg(long, value_name = "MS")]
    pub debounce: Option<u64>,
    /// Clear the screen between runs
    #[arg(long)]
    pub clear: bool,
}

/// Arguments of `aoc clean`.
#[derive(Args, Clone, Debug)]
pub struct CleanArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Also delete the shared build scratch (.aoc/build/)
    #[arg(long)]
    pub all: bool,
}

/// Arguments of `aoc submit`.
#[derive(Args, Clone, Debug)]
pub struct SubmitArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Submit this exact string instead of running the solution
    #[arg(long, value_name = "VALUE", allow_hyphen_values = true)]
    pub answer: Option<String>,
    /// Compute the answer by running the solution (the default without
    /// --answer)
    #[arg(long)]
    pub run: bool,
    /// Bypass the overridable guards
    #[arg(long)]
    pub force: bool,
    /// Skip only the confirmation prompt
    #[arg(long)]
    pub no_confirm: bool,
    /// Skip the example guard
    #[arg(long)]
    pub no_test: bool,
}

/// Arguments of `aoc answers`.
#[derive(Args, Clone, Debug)]
pub struct AnswersArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Also print the full attempt log
    #[arg(long)]
    pub all_attempts: bool,
}

/// Arguments of `aoc cooldown` (at most one mode).
#[derive(Clone, Debug, Default, Args)]
#[group(multiple = false)]
pub struct CooldownArgs {
    /// Sleep until the cooldown ends (makes no requests)
    #[arg(long)]
    pub wait: bool,
    /// Print nothing; exit 5 while a cooldown is active, otherwise 0
    #[arg(long)]
    pub check: bool,
}

/// The time basis of solve-time figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Basis {
    /// Active seconds of the solve session (default).
    Active,
    /// Time from session start to the accepted answer.
    Start,
    /// Time since the puzzle unlocked.
    Unlock,
}

/// Arguments of `aoc status`.
#[derive(Args, Clone, Debug)]
pub struct StatusArgs {
    /// The year selector.
    #[command(flatten)]
    pub year: YearArg,
    /// One line per year
    #[arg(long)]
    pub stars: bool,
    /// Draw the weekday calendar
    #[arg(long)]
    pub calendar: bool,
    /// Draw a compact grid
    #[arg(long)]
    pub grid: bool,
    /// Add solve times
    #[arg(long)]
    pub times: bool,
    /// Time basis for solve times
    #[arg(long, value_enum, value_name = "BASIS")]
    pub basis: Option<Basis>,
    /// Run `sync` first
    #[arg(long)]
    pub sync: bool,
}

/// Arguments of `aoc sync`.
#[derive(Args, Clone, Debug)]
pub struct SyncArgs {
    /// The year selector.
    #[command(flatten)]
    pub year: YearArg,
}

/// Which run time `aoc stats` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum RuntimeChoice {
    /// Fastest run.
    Best,
    /// Most recent run (default).
    Latest,
    /// Median of the runs.
    Median,
}

/// Arguments of `aoc stats` (the language filter is the global `--lang`).
#[derive(Args, Clone, Debug)]
pub struct StatsArgs {
    /// The year selector.
    #[command(flatten)]
    pub year: YearArg,
    /// Time basis for solve times
    #[arg(long, value_enum, value_name = "BASIS")]
    pub basis: Option<Basis>,
    /// Which run time to report
    #[arg(long, value_enum, value_name = "RUNTIME")]
    pub runtime: Option<RuntimeChoice>,
    /// Add solve times
    #[arg(long)]
    pub times: bool,
    /// Place this year side by side with another
    #[arg(long, value_name = "YEAR")]
    pub compare: Option<String>,
}

/// Arguments of `aoc verify`.
#[derive(Args, Clone, Debug)]
pub struct VerifyArgs {
    /// The puzzle target.
    #[command(flatten)]
    pub target: TargetArg,
    /// Check every profile that has a solution directory
    #[arg(long)]
    pub all_langs: bool,
    /// Number of solutions to run in parallel
    #[arg(long, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub jobs: u32,
    /// Stop at the first failure
    #[arg(long)]
    pub fail_fast: bool,
    /// Per-run wall-clock limit in seconds
    #[arg(long, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// Skip the build step
    #[arg(long)]
    pub no_build: bool,
}

/// Sort orders of `aoc leaderboard`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum LeaderboardSort {
    /// By local score.
    Local,
    /// By star count.
    Stars,
    /// By time of the last star.
    Time,
}

/// Arguments of `aoc leaderboard`: show a board, or manage saved boards.
#[derive(Args, Debug)]
#[command(args_conflicts_with_subcommands = true)]
pub struct LeaderboardArgs {
    /// The options for showing a board.
    #[command(flatten)]
    pub show: LeaderboardShow,
    /// Manage saved boards instead of showing one.
    #[command(subcommand)]
    pub action: Option<LeaderboardAction>,
}

/// Options for showing a private leaderboard.
#[derive(Clone, Debug, Default, Args)]
pub struct LeaderboardShow {
    /// Year of the board
    #[arg(id = "board_year", value_name = "YEAR")]
    pub year: Option<String>,
    /// Saved board name or numeric board id
    #[arg(long, value_name = "NAME-OR-ID")]
    pub id: Option<String>,
    /// Sort order
    #[arg(long, value_enum, value_name = "ORDER")]
    pub sort: Option<LeaderboardSort>,
    /// Show only the top N rows
    #[arg(long, value_name = "N")]
    pub top: Option<u32>,
    /// Bypass the 15-minute cache
    #[arg(long)]
    pub refresh: bool,
    /// Allow --refresh inside the cache window
    #[arg(long, requires = "refresh")]
    pub force: bool,
}

/// Actions that manage saved leaderboards.
#[derive(Subcommand, Debug)]
pub enum LeaderboardAction {
    /// Save a board under a name (the year is the global `--year`)
    Add {
        /// Name to save the board under
        #[arg(value_name = "NAME")]
        name: String,
        /// Numeric private leaderboard id
        #[arg(value_name = "ID")]
        id: u64,
    },
    /// Forget a saved board
    Remove {
        /// Saved board name
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// List saved boards
    List,
}

/// Actions of `aoc cache`.
#[derive(Subcommand, Debug)]
pub enum CacheAction {
    /// Print file counts and sizes
    Info,
    /// Delete cached data (cached pages by default)
    Clear(CacheClearArgs),
}

/// Arguments of `aoc cache clear` (at most one scope).
#[derive(Clone, Debug, Default, Args)]
#[group(multiple = false)]
pub struct CacheClearArgs {
    /// Cached pages and leaderboard JSON (default)
    #[arg(long)]
    pub pages: bool,
    /// Downloaded inputs (asks first)
    #[arg(long)]
    pub inputs: bool,
    /// Stored puzzle text (asks first)
    #[arg(long)]
    pub puzzles: bool,
    /// All of the above plus .aoc/build/
    #[arg(long)]
    pub all: bool,
}

/// Formats of `aoc archive --format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ArchiveFormat {
    /// Markdown (default).
    Md,
    /// JSON.
    Json,
}

/// Arguments of `aoc archive` (the profile filter is the global `--lang`).
#[derive(Args, Clone, Debug)]
pub struct ArchiveArgs {
    /// The year selector.
    #[command(flatten)]
    pub year: YearArg,
    /// Output format
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format: Option<ArchiveFormat>,
    /// Output directory (default `archive/<year>/`)
    #[arg(long, value_name = "PATH")]
    pub out: Option<PathBuf>,
    /// Include example inputs (excerpts of puzzle text)
    #[arg(long)]
    pub include_examples: bool,
}

/// Actions of `aoc state`.
#[derive(Subcommand, Debug)]
pub enum StateAction {
    /// Write personal history as JSON Lines
    Export {
        /// Output file (`-` for stdout)
        #[arg(long, value_name = "FILE", conflicts_with = "stdout")]
        out: Option<PathBuf>,
        /// Pass `-` to write to standard output
        #[arg(value_name = "-", value_parser = ["-"])]
        stdout: Option<String>,
        /// Include run history
        #[arg(long)]
        runs: bool,
    },
    /// Import a JSON Lines export (idempotent; see the global --dry-run)
    Import {
        /// The export file
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
    /// Print the database path
    Path,
    /// Run an integrity check and print the schema version
    Check,
    /// Compact the database file
    Vacuum,
    /// Delete the database (deliberately has no short form)
    Reset {
        /// Required: confirms that all history will be deleted
        #[arg(long, required = true)]
        confirm_delete_history: bool,
    },
}

/// Arguments of `aoc completions`.
#[derive(Args, Clone, Debug)]
pub struct CompletionsArgs {
    /// The shell to generate a script for
    #[arg(value_enum, value_name = "SHELL")]
    pub shell: Shell,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory as _;
    use secrecy::ExposeSecret as _;

    use super::*;

    /// Parses `args` (without the program name) or panics with the error.
    fn parse(args: &[&str]) -> Cli {
        let mut full = vec!["aoc"];
        full.extend_from_slice(args);
        Cli::try_parse_from(full).unwrap_or_else(|e| panic!("{args:?}: {e}"))
    }

    /// Parses `args` and returns the clap error kind it fails with.
    fn fail(args: &[&str]) -> clap::error::ErrorKind {
        let mut full = vec!["aoc"];
        full.extend_from_slice(args);
        Cli::try_parse_from(full).expect_err(&format!("{args:?} should fail")).kind()
    }

    #[test]
    fn clap_definition_is_internally_consistent() {
        // Panics on duplicate flags, bad group references, and so on.
        Cli::command().debug_assert();
    }

    #[test]
    fn no_arguments_is_a_usage_error_that_shows_help() {
        assert_eq!(fail(&[]), clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
    }

    #[test]
    fn unknown_command_and_flag_are_rejected() {
        assert_eq!(fail(&["bogus"]), clap::error::ErrorKind::InvalidSubcommand);
        assert_eq!(fail(&["run", "--bogus"]), clap::error::ErrorKind::UnknownArgument);
    }

    #[test]
    fn global_options_parse_before_and_after_the_command() {
        let before = parse(&["--json", "-vv", "--lang", "rust", "-y", "2024", "status"]);
        let after = parse(&["status", "--json", "-vv", "--lang", "rust", "-y", "2024"]);
        for cli in [before, after] {
            assert!(cli.global.json);
            assert_eq!(cli.global.verbose, 2);
            assert_eq!(cli.global.lang, vec!["rust"]);
            assert_eq!(cli.global.year.as_deref(), Some("2024"));
        }
    }

    #[test]
    fn every_global_option_parses_with_its_documented_spelling() {
        let cli = parse(&[
            "-y",
            "2024",
            "-d",
            "5",
            "-p",
            "both",
            "-l",
            "py",
            "--account",
            "work",
            "-C",
            "/tmp/ws",
            "--config",
            "/tmp/aoc.toml",
            "--json",
            "--color",
            "always",
            "--ascii",
            "--no-pager",
            "--offline",
            "-n",
            "-Y",
            "doctor",
        ]);
        let g = &cli.global;
        assert_eq!(g.year.as_deref(), Some("2024"));
        assert_eq!(g.day.as_deref(), Some("5"));
        assert_eq!(g.part.as_deref(), Some("both"));
        assert_eq!(g.lang, vec!["py"]);
        assert_eq!(g.account.as_deref(), Some("work"));
        assert_eq!(g.dir, Some(PathBuf::from("/tmp/ws")));
        assert_eq!(g.config, Some(PathBuf::from("/tmp/aoc.toml")));
        assert!(g.json && g.ascii && g.no_pager && g.offline && g.dry_run && g.yes);
        assert_eq!(g.color, Some(ColorChoice::Always));
    }

    #[test]
    fn long_spellings_match_the_short_ones() {
        let cli = parse(&[
            "--year",
            "2023",
            "--day",
            "7",
            "--part",
            "2",
            "--lang",
            "c",
            "--dir",
            "x",
            "--quiet",
            "--dry-run",
            "--yes",
            "doctor",
        ]);
        let g = &cli.global;
        assert_eq!(g.year.as_deref(), Some("2023"));
        assert_eq!(g.day.as_deref(), Some("7"));
        assert_eq!(g.part.as_deref(), Some("2"));
        assert_eq!(g.lang, vec!["c"]);
        assert!(g.quiet && g.dry_run && g.yes);
    }

    #[test]
    fn verbose_counts_and_conflicts_with_quiet() {
        assert_eq!(parse(&["doctor"]).global.verbose, 0);
        assert_eq!(parse(&["-v", "doctor"]).global.verbose, 1);
        assert_eq!(parse(&["-vvv", "doctor"]).global.verbose, 3);
        assert_eq!(fail(&["-q", "-v", "doctor"]), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn color_flags_conflict_and_validate() {
        assert_eq!(parse(&["--no-color", "doctor"]).global.color, None);
        assert!(parse(&["--no-color", "doctor"]).global.no_color);
        assert_eq!(
            fail(&["--no-color", "--color", "always", "doctor"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        assert_eq!(fail(&["--color", "rainbow", "doctor"]), clap::error::ErrorKind::InvalidValue);
        for (text, expected) in [
            ("auto", ColorChoice::Auto),
            ("always", ColorChoice::Always),
            ("never", ColorChoice::Never),
        ] {
            assert_eq!(parse(&["--color", text, "doctor"]).global.color, Some(expected));
        }
    }

    #[test]
    fn offline_flag_parses_as_a_plain_switch() {
        assert!(parse(&["--offline", "doctor"]).global.offline);
        assert!(!parse(&["doctor"]).global.offline);
    }

    #[test]
    fn defaults_are_all_off() {
        let g = parse(&["doctor"]).global;
        assert!(g.year.is_none() && g.day.is_none() && g.part.is_none());
        assert!(!g.json && !g.quiet && !g.ascii && !g.dry_run && !g.yes && !g.no_pager);
        assert_eq!(g.verbose, 0);
    }

    #[test]
    fn version_flag_is_handled_by_clap() {
        assert_eq!(fail(&["--version"]), clap::error::ErrorKind::DisplayVersion);
        assert_eq!(fail(&["-V"]), clap::error::ErrorKind::DisplayVersion);
        assert!(matches!(parse(&["version"]).command, Command::Version));
    }

    #[test]
    fn init_parses_all_options_and_collects_repeated_lang_presets() {
        let cli = parse(&[
            "init",
            "work",
            "--layout",
            "by-lang",
            "--lang",
            "rust",
            "--lang",
            "python",
            "--contact",
            "me@example.com",
            "--git",
            "--force",
        ]);
        assert_eq!(cli.global.lang, vec!["rust", "python"]);
        let Command::Init(init) = cli.command else { panic!("not init") };
        assert_eq!(init.dir, Some(PathBuf::from("work")));
        assert_eq!(init.layout, Some(Layout::ByLang));
        assert_eq!(init.contact.as_deref(), Some("me@example.com"));
        assert!(init.git && init.force);
    }

    #[test]
    fn lang_profile_is_the_last_one_given() {
        assert_eq!(parse(&["-l", "a", "-l", "b", "doctor"]).global.lang_profile(), Some("b"));
        assert_eq!(parse(&["doctor"]).global.lang_profile(), None);
    }

    #[test]
    fn year_positionals_do_not_shadow_the_global_year_flag() {
        for args in [
            &["status", "2023", "-y", "2024"][..],
            &["sync", "2023", "--year", "2024"],
            &["stats", "2023", "-y", "2024"],
            &["archive", "2023", "-y", "2024"],
            &["leaderboard", "2023", "-y", "2024"],
        ] {
            let cli = parse(args);
            assert_eq!(cli.global.year.as_deref(), Some("2024"), "{args:?}");
        }
    }

    #[test]
    fn init_layout_accepts_the_three_presets_only() {
        for (text, expected) in
            [("by-year", Layout::ByYear), ("by-lang", Layout::ByLang), ("flat", Layout::Flat)]
        {
            let Command::Init(init) = parse(&["init", "--layout", text]).command else { panic!() };
            assert_eq!(init.layout, Some(expected));
        }
        assert_eq!(fail(&["init", "--layout", "nested"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn auth_login_sources_are_mutually_exclusive() {
        let Command::Auth { action: AuthAction::Login(login) } =
            parse(&["auth", "login", "--session", "abc"]).command
        else {
            panic!()
        };
        assert_eq!(login.session.as_ref().unwrap().expose_secret(), "abc");
        let Command::Auth { action: AuthAction::Login(login) } =
            parse(&["auth", "login", "--stdin"]).command
        else {
            panic!()
        };
        assert!(login.stdin);
        let Command::Auth { action: AuthAction::Login(login) } =
            parse(&["auth", "login", "--from-browser", "firefox"]).command
        else {
            panic!()
        };
        assert_eq!(login.from_browser, Some(Browser::Firefox));
        assert_eq!(
            fail(&["auth", "login", "--session", "x", "--stdin"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        assert_eq!(
            fail(&["auth", "login", "--stdin", "--from-browser", "firefox"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        assert_eq!(
            fail(&["auth", "login", "--from-browser", "chrome"]),
            clap::error::ErrorKind::InvalidValue
        );
    }

    #[test]
    fn auth_login_without_a_source_parses() {
        let Command::Auth { action: AuthAction::Login(login) } = parse(&["auth", "login"]).command
        else {
            panic!()
        };
        assert!(login.session.is_none() && !login.stdin && login.from_browser.is_none());
    }

    #[test]
    fn debug_output_of_the_parsed_line_never_shows_the_session() {
        let cli = parse(&["auth", "login", "--session", "TOP-SECRET-COOKIE"]);
        assert!(!format!("{cli:?}").contains("TOP-SECRET-COOKIE"));
    }

    #[test]
    fn auth_other_actions_parse() {
        assert!(matches!(parse(&["auth", "status"]).command, Command::Auth {
            action: AuthAction::Status
        }));
        assert!(matches!(parse(&["auth", "logout"]).command, Command::Auth {
            action: AuthAction::Logout
        }));
        assert!(matches!(parse(&["auth", "list"]).command, Command::Auth {
            action: AuthAction::List
        }));
        assert_eq!(
            fail(&["auth"]),
            clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    #[test]
    fn lang_actions_parse() {
        assert!(matches!(parse(&["lang", "list"]).command, Command::Lang {
            action: LangAction::List
        }));
        let Command::Lang { action: LangAction::Show { name, resolved } } =
            parse(&["lang", "show", "rust", "--resolved"]).command
        else {
            panic!()
        };
        assert_eq!((name.as_str(), resolved), ("rust", true));
        let Command::Lang { action: LangAction::Add { name, preset, from } } =
            parse(&["lang", "add", "zig", "--preset", "c"]).command
        else {
            panic!()
        };
        assert_eq!((name.as_str(), preset.as_deref(), from), ("zig", Some("c"), None));
        let Command::Lang { action: LangAction::Add { from, .. } } =
            parse(&["lang", "add", "zig", "--from", "zig.toml"]).command
        else {
            panic!()
        };
        assert_eq!(from, Some(PathBuf::from("zig.toml")));
        assert!(matches!(parse(&["lang", "edit", "rust"]).command, Command::Lang {
            action: LangAction::Edit { .. }
        }));
        assert!(matches!(parse(&["lang", "remove", "rust"]).command, Command::Lang {
            action: LangAction::Remove { .. }
        }));
        let Command::Lang { action: LangAction::Check { name } } =
            parse(&["lang", "check"]).command
        else {
            panic!()
        };
        assert!(name.is_none());
        let Command::Lang { action: LangAction::Check { name } } =
            parse(&["lang", "check", "go"]).command
        else {
            panic!()
        };
        assert_eq!(name.as_deref(), Some("go"));
    }

    #[test]
    fn lang_add_preset_and_from_conflict_and_names_are_required() {
        assert_eq!(
            fail(&["lang", "add", "x", "--preset", "c", "--from", "f.toml"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        assert_eq!(fail(&["lang", "show"]), clap::error::ErrorKind::MissingRequiredArgument);
        assert_eq!(fail(&["lang", "remove"]), clap::error::ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn config_actions_and_scope_flags_parse_in_either_position() {
        let Command::Config(cfg) = parse(&["config", "get", "aoc.throttle_ms"]).command else {
            panic!()
        };
        assert!(matches!(cfg.action, ConfigAction::Get { ref key } if key == "aoc.throttle_ms"));
        assert!(!cfg.user && !cfg.project);

        let Command::Config(cfg) =
            parse(&["config", "--user", "set", "aoc.timeout_s", "30"]).command
        else {
            panic!()
        };
        assert!(cfg.user);
        assert!(
            matches!(cfg.action, ConfigAction::Set { ref key, ref value } if key == "aoc.timeout_s" && value == "30")
        );

        let Command::Config(cfg) = parse(&["config", "unset", "aoc.editor", "--project"]).command
        else {
            panic!()
        };
        assert!(cfg.project);
        assert!(matches!(cfg.action, ConfigAction::Unset { .. }));
    }

    #[test]
    fn config_scope_flags_conflict_and_other_actions_parse() {
        assert_eq!(
            fail(&["config", "--user", "--project", "path"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        let Command::Config(cfg) = parse(&["config", "list", "--resolved"]).command else {
            panic!()
        };
        assert!(matches!(cfg.action, ConfigAction::List { resolved: true }));
        for word in ["edit", "path", "migrate"] {
            assert!(matches!(parse(&["config", word]).command, Command::Config(_)), "{word}");
        }
    }

    #[test]
    fn config_set_accepts_hyphen_values() {
        let Command::Config(cfg) = parse(&["config", "set", "aoc.timeout_s", "-1"]).command else {
            panic!()
        };
        assert!(matches!(cfg.action, ConfigAction::Set { ref value, .. } if value == "-1"));
    }

    #[test]
    fn fetch_options_and_defaults() {
        let Command::Fetch(fetch) = parse(&["fetch"]).command else { panic!() };
        assert!(fetch.target.target.is_none());
        assert_eq!(fetch.what, vec![FetchWhat::All]);
        assert_eq!(fetch.format, PuzzleFormat::Md);
        assert!(!fetch.refresh);

        let Command::Fetch(fetch) = parse(&[
            "fetch",
            "2024/1-3",
            "--what",
            "input,puzzle",
            "--refresh",
            "--format",
            "html",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(fetch.target.target.as_deref(), Some("2024/1-3"));
        assert_eq!(fetch.what, vec![FetchWhat::Input, FetchWhat::Puzzle]);
        assert!(fetch.refresh);
        assert_eq!(fetch.format, PuzzleFormat::Html);
        assert_eq!(fail(&["fetch", "--what", "everything"]), clap::error::ErrorKind::InvalidValue);
        assert_eq!(fail(&["fetch", "--format", "pdf"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn show_options_use_the_global_part() {
        let cli = parse(&["show", "5", "--part", "2", "--raw", "--examples", "--pager"]);
        assert_eq!(cli.global.part.as_deref(), Some("2"));
        let Command::Show(show) = cli.command else { panic!() };
        assert_eq!(show.target.target.as_deref(), Some("5"));
        assert!(show.raw && show.examples && show.pager);
    }

    #[test]
    fn open_page_flags_are_mutually_exclusive() {
        for flag in ["--puzzle", "--input", "--leaderboard", "--stats"] {
            assert!(Cli::try_parse_from(["aoc", "open", flag, "--print"]).is_ok(), "{flag}");
        }
        assert_eq!(
            fail(&["open", "--puzzle", "--input"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        assert_eq!(
            fail(&["open", "--leaderboard", "--stats"]),
            clap::error::ErrorKind::ArgumentConflict
        );
        let Command::Open(open) = parse(&["open", "2024/5", "--stats", "--print"]).command else {
            panic!()
        };
        assert!(open.stats && open.print && !open.puzzle);
    }

    #[test]
    fn examples_take_the_target_before_the_action() {
        let Command::Examples(ex) = parse(&["examples", "2024/5", "list"]).command else {
            panic!()
        };
        assert_eq!(ex.target.target.as_deref(), Some("2024/5"));
        assert!(matches!(ex.action, ExamplesAction::List));

        let Command::Examples(ex) = parse(&["examples", "list"]).command else { panic!() };
        assert!(ex.target.target.is_none());
        assert!(matches!(ex.action, ExamplesAction::List));
    }

    #[test]
    fn examples_actions_parse() {
        let Command::Examples(ex) = parse(&["examples", "show", "2", "--part", "1"]).command else {
            panic!()
        };
        assert!(matches!(ex.action, ExamplesAction::Show { n: 2 }));
        let Command::Examples(ex) = parse(&["examples", "edit", "3"]).command else { panic!() };
        assert!(matches!(ex.action, ExamplesAction::Edit { n: 3 }));
        let Command::Examples(ex) = parse(&["examples", "remove", "1"]).command else { panic!() };
        assert!(matches!(ex.action, ExamplesAction::Remove { n: 1 }));
        let Command::Examples(ex) = parse(&["examples", "extract", "--retry", "--pick"]).command
        else {
            panic!()
        };
        assert!(matches!(ex.action, ExamplesAction::Extract { retry: true, pick: true }));
        assert_eq!(
            fail(&["examples"]),
            clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
        assert_eq!(fail(&["examples", "show"]), clap::error::ErrorKind::MissingRequiredArgument);
        assert_eq!(fail(&["examples", "show", "x"]), clap::error::ErrorKind::ValueValidation);
    }

    #[test]
    fn examples_add_takes_expect_and_one_input_source() {
        let Command::Examples(ex) =
            parse(&["examples", "add", "--expect", "143", "--input", "in.txt"]).command
        else {
            panic!()
        };
        let ExamplesAction::Add { expect, input, stdin } = ex.action else { panic!() };
        assert_eq!((expect.as_str(), input, stdin), ("143", Some(PathBuf::from("in.txt")), None));

        let Command::Examples(ex) = parse(&["examples", "add", "--expect", "-5", "-"]).command
        else {
            panic!()
        };
        let ExamplesAction::Add { expect, input, stdin } = ex.action else { panic!() };
        assert_eq!((expect.as_str(), input, stdin.as_deref()), ("-5", None, Some("-")));

        assert_eq!(fail(&["examples", "add"]), clap::error::ErrorKind::MissingRequiredArgument);
        assert_eq!(
            fail(&["examples", "add", "--expect", "1", "--input", "f", "-"]),
            clap::error::ErrorKind::ArgumentConflict
        );
    }

    #[test]
    fn new_and_start_options_parse() {
        let Command::New(new) =
            parse(&["new", "2024/1-5", "--template", "alt", "--fetch", "--force", "--open"])
                .command
        else {
            panic!()
        };
        assert_eq!(new.target.target.as_deref(), Some("2024/1-5"));
        assert_eq!(new.template.as_deref(), Some("alt"));
        assert!(new.fetch && new.force && new.open);

        let Command::Start(start) =
            parse(&["start", "--wait", "--editor", "--no-show", "--bell", "--max-wait", "2h"])
                .command
        else {
            panic!()
        };
        assert!(start.wait && start.editor && start.no_show && start.bell);
        assert_eq!(start.max_wait.as_deref(), Some("2h"));
    }

    #[test]
    fn run_options_and_trailing_arguments_parse() {
        let Command::Run(run) = parse(&[
            "run",
            "5.1",
            "-i",
            "example",
            "--example",
            "2",
            "--time",
            "--no-build",
            "--timeout",
            "30",
            "--",
            "--verbose",
            "x",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(run.target.target.as_deref(), Some("5.1"));
        assert_eq!(run.input.as_deref(), Some("example"));
        assert_eq!(run.example, Some(2));
        assert!(run.time && run.no_build);
        assert_eq!(run.timeout, Some(30));
        assert_eq!(run.extra, vec!["--verbose", "x"]);
    }

    #[test]
    fn run_input_accepts_a_dash_and_long_spelling() {
        let Command::Run(run) = parse(&["run", "--input", "-"]).command else { panic!() };
        assert_eq!(run.input.as_deref(), Some("-"));
        assert_eq!(run.extra, [""; 0]);
        assert_eq!(fail(&["run", "--timeout", "soon"]), clap::error::ErrorKind::ValueValidation);
    }

    #[test]
    fn test_options_and_jobs_validation() {
        let Command::Test(test) = parse(&["test"]).command else { panic!() };
        assert_eq!(test.jobs, 1);
        let Command::Test(test) = parse(&[
            "test",
            "5",
            "--example",
            "1",
            "--watch",
            "--fail-fast",
            "--jobs",
            "4",
            "--strict",
            "--timeout",
            "10",
            "--no-build",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(test.example, Some(1));
        assert!(test.watch && test.fail_fast && test.strict && test.no_build);
        assert_eq!((test.jobs, test.timeout), (4, Some(10)));
        assert_eq!(fail(&["test", "--jobs", "0"]), clap::error::ErrorKind::ValueValidation);
    }

    #[test]
    fn bench_options_parse() {
        let Command::Bench(bench) = parse(&[
            "bench",
            "5.1",
            "--runs",
            "20",
            "--warmup",
            "3",
            "--input",
            "real",
            "--label",
            "before",
            "--compare",
            "3f2a9c1",
            "--compare-langs",
            "--export",
            "csv,json",
            "--timeout",
            "60",
            "--no-build",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!((bench.runs, bench.warmup), (Some(20), Some(3)));
        assert_eq!(bench.input.as_deref(), Some("real"));
        assert_eq!(bench.label.as_deref(), Some("before"));
        assert_eq!(bench.compare.as_deref(), Some("3f2a9c1"));
        assert!(bench.compare_langs && bench.no_build);
        assert_eq!(bench.export, vec![ExportFormat::Csv, ExportFormat::Json]);
        assert_eq!(bench.timeout, Some(60));
        assert_eq!(fail(&["bench", "--export", "xml"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn watch_options_and_defaults() {
        let Command::Watch(watch) = parse(&["watch"]).command else { panic!() };
        assert_eq!(watch.command, WatchCommand::Test);
        assert!(watch.debounce.is_none());
        let Command::Watch(watch) =
            parse(&["watch", "--cmd", "run", "--example", "2", "--debounce", "500", "--clear"])
                .command
        else {
            panic!()
        };
        assert_eq!(watch.command, WatchCommand::Run);
        assert_eq!((watch.example, watch.debounce), (Some(2), Some(500)));
        assert!(watch.clear);
        assert_eq!(fail(&["watch", "--cmd", "bench"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn clean_submit_and_answers_options_parse() {
        let Command::Clean(clean) = parse(&["clean", "2024/all", "--all"]).command else {
            panic!()
        };
        assert!(clean.all);

        let Command::Submit(submit) = parse(&[
            "submit",
            "5.2",
            "--answer",
            "-17",
            "--run",
            "--force",
            "--no-confirm",
            "--no-test",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(submit.answer.as_deref(), Some("-17"), "negative answers must parse");
        assert!(submit.run && submit.force && submit.no_confirm && submit.no_test);

        let Command::Answers(answers) = parse(&["answers", "--all-attempts"]).command else {
            panic!()
        };
        assert!(answers.all_attempts);
    }

    #[test]
    fn cooldown_modes_are_exclusive() {
        assert!(matches!(
            parse(&["cooldown"]).command,
            Command::Cooldown(CooldownArgs { wait: false, check: false })
        ));
        assert!(matches!(
            parse(&["cooldown", "--wait"]).command,
            Command::Cooldown(CooldownArgs { wait: true, .. })
        ));
        assert!(matches!(
            parse(&["cooldown", "--check"]).command,
            Command::Cooldown(CooldownArgs { check: true, .. })
        ));
        assert_eq!(
            fail(&["cooldown", "--wait", "--check"]),
            clap::error::ErrorKind::ArgumentConflict
        );
    }

    #[test]
    fn status_sync_and_stats_options_parse() {
        let Command::Status(status) = parse(&[
            "status",
            "2024",
            "--stars",
            "--calendar",
            "--grid",
            "--times",
            "--basis",
            "unlock",
            "--sync",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(status.year.year.as_deref(), Some("2024"));
        assert!(status.stars && status.calendar && status.grid && status.times && status.sync);
        assert_eq!(status.basis, Some(Basis::Unlock));

        let Command::Status(status) = parse(&["status", "all"]).command else { panic!() };
        assert_eq!(status.year.year.as_deref(), Some("all"));

        let Command::Sync(sync) = parse(&["sync", "all", "--dry-run"]).command else { panic!() };
        assert_eq!(sync.year.year.as_deref(), Some("all"));

        let Command::Stats(stats) = parse(&[
            "stats",
            "2024",
            "--basis",
            "start",
            "--runtime",
            "median",
            "--times",
            "--compare",
            "2023",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(stats.basis, Some(Basis::Start));
        assert_eq!(stats.runtime, Some(RuntimeChoice::Median));
        assert!(stats.times);
        assert_eq!(stats.compare.as_deref(), Some("2023"));
        assert_eq!(fail(&["stats", "--basis", "never"]), clap::error::ErrorKind::InvalidValue);
        assert_eq!(fail(&["stats", "--runtime", "worst"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn verify_options_parse() {
        let Command::Verify(verify) = parse(&[
            "verify",
            "2024/all",
            "--all-langs",
            "--jobs",
            "8",
            "--fail-fast",
            "--timeout",
            "5",
            "--no-build",
        ])
        .command
        else {
            panic!()
        };
        assert!(verify.all_langs && verify.fail_fast && verify.no_build);
        assert_eq!((verify.jobs, verify.timeout), (8, Some(5)));
        let cli = parse(&["verify", "--lang", "rust"]);
        assert_eq!(cli.global.lang, vec!["rust"]);
    }

    #[test]
    fn countdown_uses_the_global_year_and_day() {
        let cli = parse(&["countdown", "--year", "2025", "--day", "3"]);
        assert!(matches!(cli.command, Command::Countdown));
        assert_eq!(
            (cli.global.year.as_deref(), cli.global.day.as_deref()),
            (Some("2025"), Some("3"))
        );
    }

    #[test]
    fn leaderboard_shows_or_manages_boards() {
        let Command::Leaderboard(lb) = parse(&["leaderboard"]).command else { panic!() };
        assert!(lb.action.is_none() && lb.show.year.is_none());

        let Command::Leaderboard(lb) = parse(&[
            "leaderboard",
            "2024",
            "--id",
            "friends",
            "--sort",
            "stars",
            "--top",
            "5",
            "--refresh",
            "--force",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(lb.show.year.as_deref(), Some("2024"));
        assert_eq!(lb.show.id.as_deref(), Some("friends"));
        assert_eq!(lb.show.sort, Some(LeaderboardSort::Stars));
        assert_eq!(lb.show.top, Some(5));
        assert!(lb.show.refresh && lb.show.force);

        let cli = parse(&["leaderboard", "add", "friends", "123456", "--year", "2024"]);
        assert_eq!(cli.global.year.as_deref(), Some("2024"));
        let Command::Leaderboard(lb) = cli.command else { panic!() };
        assert!(
            matches!(lb.action, Some(LeaderboardAction::Add { ref name, id: 123_456 }) if name == "friends")
        );

        let Command::Leaderboard(lb) = parse(&["leaderboard", "remove", "friends"]).command else {
            panic!()
        };
        assert!(matches!(lb.action, Some(LeaderboardAction::Remove { .. })));
        let Command::Leaderboard(lb) = parse(&["leaderboard", "list"]).command else { panic!() };
        assert!(matches!(lb.action, Some(LeaderboardAction::List)));
    }

    #[test]
    fn leaderboard_force_requires_refresh_and_ids_must_be_numeric() {
        assert_eq!(
            fail(&["leaderboard", "--force"]),
            clap::error::ErrorKind::MissingRequiredArgument
        );
        assert_eq!(
            fail(&["leaderboard", "add", "n", "abc"]),
            clap::error::ErrorKind::ValueValidation
        );
        assert_eq!(fail(&["leaderboard", "--sort", "alpha"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn cache_actions_parse_and_scopes_are_exclusive() {
        assert!(matches!(parse(&["cache", "info"]).command, Command::Cache {
            action: CacheAction::Info
        }));
        let Command::Cache { action: CacheAction::Clear(clear) } =
            parse(&["cache", "clear"]).command
        else {
            panic!()
        };
        assert!(!clear.pages && !clear.inputs && !clear.puzzles && !clear.all);
        for flag in ["--pages", "--inputs", "--puzzles", "--all"] {
            assert!(Cli::try_parse_from(["aoc", "cache", "clear", flag]).is_ok(), "{flag}");
        }
        assert_eq!(
            fail(&["cache", "clear", "--pages", "--all"]),
            clap::error::ErrorKind::ArgumentConflict
        );
    }

    #[test]
    fn archive_options_parse() {
        let Command::Archive(archive) = parse(&[
            "archive",
            "2024",
            "--format",
            "json",
            "--out",
            "dist",
            "--include-examples",
            "--lang",
            "rust",
        ])
        .command
        else {
            panic!()
        };
        assert_eq!(archive.year.year.as_deref(), Some("2024"));
        assert_eq!(archive.format, Some(ArchiveFormat::Json));
        assert_eq!(archive.out, Some(PathBuf::from("dist")));
        assert!(archive.include_examples);
        assert_eq!(fail(&["archive", "--format", "pdf"]), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn state_actions_parse() {
        let Command::State { action: StateAction::Export { out, stdout, runs } } =
            parse(&["state", "export", "--out", "h.jsonl", "--runs"]).command
        else {
            panic!()
        };
        assert_eq!((out, stdout, runs), (Some(PathBuf::from("h.jsonl")), None, true));
        let Command::State { action: StateAction::Export { out, stdout, .. } } =
            parse(&["state", "export", "-"]).command
        else {
            panic!()
        };
        assert_eq!((out, stdout.as_deref()), (None, Some("-")));
        assert_eq!(
            fail(&["state", "export", "--out", "f", "-"]),
            clap::error::ErrorKind::ArgumentConflict
        );

        let cli = parse(&["state", "import", "h.jsonl", "--dry-run"]);
        assert!(cli.global.dry_run);
        assert!(matches!(cli.command, Command::State { action: StateAction::Import { .. } }));
        for (word, ok) in [("path", 0), ("check", 1), ("vacuum", 2)] {
            let Command::State { action } = parse(&["state", word]).command else { panic!() };
            let matched = matches!(
                (ok, action),
                (0, StateAction::Path) | (1, StateAction::Check) | (2, StateAction::Vacuum)
            );
            assert!(matched, "{word}");
        }
    }

    #[test]
    fn state_reset_requires_the_long_confirmation_flag() {
        assert_eq!(fail(&["state", "reset"]), clap::error::ErrorKind::MissingRequiredArgument);
        assert_eq!(
            fail(&["state", "reset", "--yes"]),
            clap::error::ErrorKind::MissingRequiredArgument
        );
        assert_eq!(
            fail(&["state", "reset", "-Y"]),
            clap::error::ErrorKind::MissingRequiredArgument
        );
        assert!(matches!(
            parse(&["state", "reset", "--confirm-delete-history"]).command,
            Command::State { action: StateAction::Reset { confirm_delete_history: true } }
        ));
    }

    #[test]
    fn completions_accept_exactly_the_five_spec_shells() {
        for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
            assert!(Cli::try_parse_from(["aoc", "completions", shell]).is_ok(), "{shell}");
        }
        assert_eq!(fail(&["completions", "nushell"]), clap::error::ErrorKind::InvalidValue);
        assert_eq!(fail(&["completions"]), clap::error::ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn doctor_and_countdown_take_no_positionals() {
        assert!(matches!(parse(&["doctor"]).command, Command::Doctor));
        assert_eq!(fail(&["doctor", "extra"]), clap::error::ErrorKind::UnknownArgument);
    }

    #[cfg(not(feature = "man"))]
    #[test]
    fn man_is_absent_without_its_feature() {
        assert_eq!(fail(&["man"]), clap::error::ErrorKind::InvalidSubcommand);
    }

    #[cfg(feature = "man")]
    #[test]
    fn man_exists_with_its_feature() {
        assert!(matches!(parse(&["man"]).command, Command::Man));
    }

    #[test]
    fn every_subcommand_has_help_text() {
        fn walk(cmd: &clap::Command, path: &str) {
            for sub in cmd.get_subcommands() {
                let name = format!("{path} {}", sub.get_name());
                if sub.get_name() != "help" {
                    assert!(sub.get_about().is_some(), "{name} has no help text");
                }
                walk(sub, &name);
            }
        }
        walk(&Cli::command(), "aoc");
    }

    #[test]
    fn every_argument_has_help_text() {
        fn walk(cmd: &clap::Command, path: &str) {
            for arg in cmd.get_arguments() {
                let id = arg.get_id().as_str();
                if id == "help" || id == "version" {
                    continue;
                }
                assert!(arg.get_help().is_some(), "{path} --{id} has no help text");
            }
            for sub in cmd.get_subcommands() {
                walk(sub, &format!("{path} {}", sub.get_name()));
            }
        }
        walk(&Cli::command(), "aoc");
    }
}
