# aockit

A fast, language-agnostic command-line tool that handles the entire Advent of Code (AoC) workflow from a single binary.

Think of `aockit` as a game console and each language profile as a cartridge. The console defines a simple contract (input arrives on `stdin`, your answer prints to `stdout`), and you can plug in Rust, Python, Go, C++, TypeScript, Bash, or any other language you enjoy solving puzzles with.

## Features

- **End-to-end daily workflow:** Wait for midnight unlock, download puzzles and inputs, scaffold starter files, run examples on file save, benchmark solutions, and submit answers.
- **Truly language-agnostic:** Includes ready-to-use presets for directory projects (`rust`, `cpp-cmake`) and single-file scripts (`rust-script`, `rust-single`, `python`, `python-uv`, `node`, `node-ts`, `deno`, `bun`, `go`, `java`, `c`, `cpp`, `bash`).
- **Built-in submission guards:** Checks your answer locally before talking to the server. It blocks empty outputs, duplicate wrong guesses, integer guesses outside known `too high` / `too low` bounds, active cooldowns, and solutions failing example tests.
- **Polite to Advent of Code:** Sends a descriptive `User-Agent` with your contact info, throttles requests across concurrent processes, caches immutable inputs locally, backs off on `429` and `5xx` responses, and never polls in the background.
- **Durable local history:** Tracks every attempt, solve session, and benchmark run in a local SQLite database (`.aockit/state.db`) with JSON export and import.
- **Scriptable by design:** Predictable exit codes (`0` through `10` and `130`), `--json` output on every data command, and zero interactive prompts when disconnected from a terminal.

## Installation

### Cargo (All Platforms)

If you have a Rust toolchain installed (Rust 1.85+):

```bash
cargo install aockit
```

### Homebrew (macOS & Linux)

```bash
brew install aockit
```

### Linux Packages

**Arch Linux (AUR)**

```bash
paru -S aockit
# or
yay -S aockit
```

**Debian / Ubuntu**
Download the latest `.deb` package from the [Releases](https://github.com/princemuel/aockit/releases) page and install it:

```bash
curl -LO https://github.com/princemuel/aockit/releases/latest/download/aockit_0.1.0_amd64.deb
sudo dpkg -i aockit_0.1.0_amd64.deb
```

**Fedora / RHEL**
Download the latest `.rpm` package from the [Releases](https://github.com/princemuel/aockit/releases) page:

```bash
sudo dnf install https://github.com/princemuel/aockit/releases/latest/download/aockit-0.1.0-1.x86_64.rpm
```

**Alpine Linux**

```bash
apk add aockit
```

**Nix / NixOS**

```bash
nix profile install nixpkgs#aockit
```

### Prebuilt Binaries (Linux, macOS, Windows)

Download the archive for your platform from the [Releases](https://github.com/princemuel/aockit/releases) page, extract the `aockit` binary, and place it somewhere in your `PATH` (such as `~/.local/bin` or `/usr/local/bin`).

> **Note:** Full process-group timeout enforcement and CPU/memory stats are supported on Linux and macOS. Native Windows support is planned for v1.1.

### Shell Completions

Generate tab-completion scripts for your shell:

```bash
aockit completions bash > ~/.local/share/bash-completion/completions/aockit
aockit completions zsh  > ~/.zfunc/_aockit
aockit completions fish > ~/.config/fish/completions/aockit.fish
```

PowerShell and Elvish are also supported (`powershell`, `elvish`).

## Quick Start

### 1. Initialize a workspace

Create a new directory (or run inside an existing repository) and pick the languages you want to use. Advent of Code asks automated tools to include contact details in their `User-Agent`, so `aockit` will prompt for yours if you omit `--contact`:

```bash
mkdir advent-of-code && cd advent-of-code
aockit init --lang rust --lang python --contact "you@example.com"
```

### 2. Log in

Grab your `session` cookie from `adventofcode.com` in your browser's developer tools, or import it directly from Firefox:

```bash
# Import directly from Firefox
aockit auth login --from-browser firefox

# Or paste it interactively (hidden input)
aockit auth login
```

Verify that your session works at any time:

```bash
aockit auth status
```

### 3. Solve a puzzle

During December, one command handles the whole midnight routine:

```bash
aockit start --wait --editor
```

This sleeps locally until the puzzle unlocks (`00:00 UTC-5`), downloads your personal input and puzzle text, extracts sample inputs and expected answers, scaffolds your starter files, and opens your `$EDITOR`.

While coding, run your solution against the extracted examples every time you save:

```bash
aockit watch
```

When the examples pass, run against your real input and submit:

```bash
aockit run
aockit submit
```

Once Part 1 is accepted, `aockit` automatically refreshes the puzzle page, extracts Part 2 examples, and readies your next submission.

## Target Syntax

Every puzzle command accepts a flexible `TARGET` written as `[year/][days][.parts]`. When you omit the year or day, `aockit` infers them from your current directory, today's date in December, or your last-used target.

```bash
aockit show 5              # Read Day 5 puzzle in the terminal
aockit run 5.1             # Run Day 5, Part 1
aockit run 2024/5.2        # Run Year 2024, Day 5, Part 2
aockit test today          # Test today's puzzle against examples
aockit bench latest        # Benchmark the most recently unlocked day
aockit verify 2024/1-12    # Re-run solved solutions for Days 1 through 12
aockit status all          # View star progress across every year
```

## Everyday Commands

| Command                  | What it does                                                                                                            |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| `aockit start`           | Wait for unlock, fetch puzzle and input, scaffold files, and open your editor                                           |
| `aockit fetch [TARGET]`  | Download input, cache puzzle Markdown, and extract example cases                                                        |
| `aockit new [TARGET]`    | Scaffold solution files from a language template                                                                        |
| `aockit watch [TARGET]`  | Poll solution files and re-run `test` (or `run`) on save                                                                |
| `aockit test [TARGET]`   | Run your solution against extracted and manual examples                                                                 |
| `aockit run [TARGET]`    | Execute your solution on your real input (or a custom file)                                                             |
| `aockit bench [TARGET]`  | Measure min, median, mean, max, and RSD across sequential runs, or `--compare` against a git commit or another language |
| `aockit submit [TARGET]` | Run local safety guards and submit your answer for the next unsolved part                                               |
| `aockit verify [TARGET]` | Regression-test all solved parts against your stored accepted answers                                                   |
| `aockit status [YEAR]`   | Print a progress table, `--calendar`, or `--grid` of your stars and solve times                                         |
| `aockit stats [YEAR]`    | Summarize first-try rate, solve time distributions, and language runtimes                                               |
| `aockit sync [YEAR]`     | Pull your star progress and accepted answers from the site onto a new machine                                           |
| `aockit leaderboard`     | View cached private leaderboards (`add`, `remove`, `list`)                                                              |
| `aockit archive [YEAR]`  | Generate a shareable Markdown write-up and star table without leaking inputs or puzzle text                             |
| `aockit doctor`          | Check config validity, session health, system clock drift, and installed toolchains                                     |

---

## Workspace Layout

Running `aockit init` sets up a clean, git-friendly folder structure. Inputs, puzzle text, and local state are automatically added to `.gitignore` so you never accidentally commit copyrighted puzzle content.

```text
advent-of-code/
├── aockit.toml              # Configuration, path templates, leaderboards, and language profiles
├── templates/               # Starter templates using @@token@@ placeholders
├── .aockit/                 # SQLite database (state.db), HTML cache, and build scratch (gitignored)
├── inputs/2024/05.txt       # Your personal puzzle inputs (gitignored)
├── puzzles/2024/05.md       # Cached Markdown puzzle descriptions (gitignored)
├── examples/2024/05/        # Extracted and custom test cases: 1.1.in, 1.1.out, 2.1.in (committable)
└── 2024/day05/rust/         # Your solution code (committable)
```

## How Language Profiles Work

`aockit` never parses your source code. Instead, each language is configured in `aockit.toml` as a profile describing how to build and run it:

```toml
[profiles.python]
layout   = "file"
ext      = "py"
file     = "{year}/day{day:02}/{lang}.{ext}"
template = "templates/python.py"
check    = ["python3", "--version"]
run      = ["python3", "{file}", "{part}"]
```

By default, every starter template follows a simple contract:

1. Read the puzzle input from `stdin`.
2. Read the requested part (`1` or `2`) from the first command-line argument.
3. Print the answer on the last non-empty line of `stdout` (use `stderr` for debug prints).

If you prefer passing inputs as file paths, selecting parts via `AOC_PART`, printing both parts in a single run (`both-lines`), or extracting answers via a line prefix (`prefix:Answer:`), you can customize that per profile in `aockit.toml`.

## Troubleshooting & Safety

- **Health check:** Run `aockit doctor` to diagnose expired cookies, missing compilers, clock skew, or missing `.gitignore` rules.
