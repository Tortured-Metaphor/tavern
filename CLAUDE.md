# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

- Build: `cargo build` (release: `cargo build --release`)
- Run: `cargo run -- [--menu|--drink|--rumor|--barkeep|--full]`
- Test: `cargo test` (single test: `cargo test <name>`)
- Lint: `cargo clippy` / format: `cargo fmt`

## Architecture

Single-binary Rust CLI. All logic lives in `src/main.rs` (~280 lines, no modules yet).

- `Cli` (clap derive): five boolean flags (`--menu`, `--drink`, `--rumor`, `--barkeep`, `--full`). Default with no flags = same as `--full`. The section-selection logic is `show_all = cli.full || (!menu && !drink && !rumor && !barkeep)` in `main`; each section then renders if `show_all || cli.<flag>` — keep this pattern when adding new sections.
- Generator functions (`gen_tavern_name`, `gen_food_item`, `gen_drink`, `gen_barkeep`, `gen_rumor`) each own their own word-list `Vec`s and `rand::thread_rng()`, returning preformatted strings. Content is expanded by editing these inline lists.
- Output uses raw ANSI escape codes (`\x1b[...m`) inline in format strings for bold/dim/yellow — no color crate. Preserve this style for consistency.
- Companion project: [loot-cli](https://crates.io/crates/loot-cli). Tavern is intentionally tone-matched (fantasy + dry humor) — new content should fit that voice.
