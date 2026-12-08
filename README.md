# rust-agent-skills

**Teach your AI coding agent to write Rust like a senior Rust engineer.**

[![CI](https://github.com/XWvoo/rust-agent-skills/actions/workflows/ci.yml/badge.svg)](https://github.com/XWvoo/rust-agent-skills/actions/workflows/ci.yml)
![skills](https://img.shields.io/badge/skills-10-orange)
![license](https://img.shields.io/badge/license-MIT-blue)

AI agents write Rust that *compiles*, but often not Rust you'd want to merge: `.clone()` everywhere to silence the borrow checker, `unwrap()` on user input, `std::thread::sleep` inside async code, `anyhow` leaking out of library APIs.

This repo is a set of **Agent Skills**: small `SKILL.md` playbooks that an agent loads when the task needs them. Each one turns hard-won Rust experience into rules, examples, and a checklist the agent follows before it says it's done.

```text
You:    "add retries to the HTTP client and handle the errors properly"
Agent:  loads rust-error-handling + rust-async-tokio
        → thiserror enum for the library, timeout on every call,
          no lock held across .await, tests for each error variant
```

## The skills

| Skill | The agent uses it when… | What changes |
|---|---|---|
| [`rust-error-handling`](skills/rust-error-handling/SKILL.md) | adding error types, replacing `unwrap` | `thiserror` in libs, `anyhow` + context in apps, no panics on input |
| [`rust-ownership-borrowing`](skills/rust-ownership-borrowing/SKILL.md) | hitting E0502, E0382, "does not live long enough" | fixes the ownership design instead of adding `.clone()` |
| [`rust-async-tokio`](skills/rust-async-tokio/SKILL.md) | writing async code, "future is not Send" | no blocking calls, no guards across `.await`, cancel-safe `select!` |
| [`rust-api-design`](skills/rust-api-design/SKILL.md) | creating public types and functions | Rust API Guidelines: naming, newtypes, builders, `#[non_exhaustive]` |
| [`rust-testing`](skills/rust-testing/SKILL.md) | adding tests or fixing a bug | test-first bug fixes, async/time tests, proptest, insta |
| [`rust-performance`](skills/rust-performance/SKILL.md) | asked to make something faster | profile → benchmark → change → report numbers |
| [`rust-unsafe`](skills/rust-unsafe/SKILL.md) | touching `unsafe`, FFI, raw pointers | minimal blocks, `// SAFETY:` comments, Miri |
| [`rust-project-setup`](skills/rust-project-setup/SKILL.md) | starting a crate or adding CI | workspace layout, lints, `cargo deny`, 3-OS CI |
| [`rust-cli`](skills/rust-cli/SKILL.md) | building a command-line tool | clap derive, stdout/stderr discipline, exit codes, `--json` |
| [`rust-code-review`](skills/rust-code-review/SKILL.md) | reviewing code, or finishing any change | prioritized review: blockers → should-fix → nits |

## Install

**Claude Code** (all your projects):

```bash
curl -fsSL https://raw.githubusercontent.com/XWvoo/rust-agent-skills/main/install.sh | sh
```

**Just one project** (commit it so your whole team gets the skills):

```bash
git clone https://github.com/XWvoo/rust-agent-skills
./rust-agent-skills/install.sh --project
```

**Any other agent** that reads `SKILL.md` folders — point the installer at its skills folder:

```bash
./install.sh --dir path/to/your/agent/skills
```

Agents without skill support can still use them: paste a `SKILL.md` into your project rules or `AGENTS.md`.

## How a skill works

```text
skills/rust-async-tokio/
└── SKILL.md
    ├── frontmatter   name + description   ← the agent reads ONLY this until it's relevant
    └── body          rules, examples,     ← loaded on demand, when the task matches
                      checklist
```

Because only the short description sits in the agent's context until it's needed, you can install all ten without slowing anything down.

## Every rule is tested

Advice that doesn't compile is worse than no advice. This repo is a Cargo workspace:

| Crate | What it does |
|---|---|
| [`tools/skillcheck`](tools/skillcheck) | A Rust CLI that validates any Agent Skills folder: frontmatter, name/folder match, description length and triggers, unclosed code fences, broken links. 24 tests, including end-to-end CLI tests |
| [`examples/error-handling`](examples/error-handling/src/lib.rs) | The error-handling skill's patterns as real, tested code |
| [`examples/async-patterns`](examples/async-patterns/src/lib.rs) | Bounded concurrency, deadlines, `spawn_blocking`, graceful shutdown — tested with Tokio's paused clock |

CI runs `skillcheck --strict`, `cargo fmt`, `clippy -D warnings`, and the tests on Linux, macOS, and Windows on every push.

### Use `skillcheck` on your own skills

```bash
cargo install --git https://github.com/XWvoo/rust-agent-skills skillcheck
skillcheck ~/.claude/skills
```

No Rust? Download a prebuilt binary for Linux, macOS or Windows from [Releases](https://github.com/XWvoo/rust-agent-skills/releases).

```text
[WARN] my-deploy-skill
       warning: `description` should say when to use the skill (e.g. "Use when ...") so agents trigger it
[FAIL] notes
       error: `name` must be lowercase kebab-case (a-z, 0-9, -), got `Notes`
       error: `name` is `Notes` but the folder is `notes`; they must match
[ OK ] rust-async-tokio

3 skills checked, 2 errors, 1 warning
```

Flags: `--strict` (warnings fail), `--json` (for scripts), `--format github` (annotations that show up inline on pull requests). Exit code 0 = pass, 1 = issues found, 2 = couldn't run.

It understands real Markdown: `~~~` and nested fences, link titles, `<angle-bracket>` links, images, and links inside `inline code` (ignored).

## Contributing

New skills and fixes are welcome. A good skill:

1. Solves a mistake agents **actually make** — include a before/after.
2. Has a description that says *what* and *"Use when…"*.
3. Ends with a checklist the agent can verify.
4. Passes `cargo run -p skillcheck -- skills --strict`.
5. Adds a tested example under `examples/` if it contains non-trivial code.

## License

MIT
