# Contributing to DiaCraft

Thank you for helping. [`AGENTS.md`](AGENTS.md) holds the rules every change follows, whether a person or a coding agent makes it:
where code and behaviour may come from, assets, the never-crash rules, the architecture and the tests. Read it first.

## Build

- Rust 1.95 or newer (CI uses 1.100.1), with `rustup target add wasm32-unknown-unknown` for the web build's checks.
- On Linux, the window-system and font development packages: `pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev
  libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev libfreetype-dev` (and a Vulkan or OpenGL driver to run the window).
- `cargo build --workspace` builds everything; `cargo run --release -p diacraft` runs the app, and `cargo run -p diacraft-cli -- --help`
  the command line. Fonts are an optional input (`CRAFT_FONTS_DIR`): everything builds, tests and runs without them.

## Test and check

- `cargo xtask ci` runs every gate: fmt, clippy, the fuzz check, the Kani check, the tests, the doctests, and the checks of assets,
  names, docs, the website, licences, the parity checklist, the crate layers and the WASM build. It needs `cargo-nextest` and
  `cargo-deny` (`docs/development.md` gives the versions).
- While you work, run the tests you are writing: `cargo nextest run -p <crate>` (or `cargo test -p <crate>`).
- `cargo xtask kani` proves the Kani harnesses (the release run took about two and a half hours; it needs Kani, `docs/development.md`, "Proofs").
- For a change in the window, look at it: `docs/control-protocol.md` says how to take a screenshot from a script.

## Pick up an issue

Issues whose titles start with `[HELP-NEEDED]` are features we would welcome help with; they are labelled `help wanted`, and `good
first issue` marks the small ones. Each says what is missing, what done looks like, and which files to start from.

- **Ask to be assigned.** To take an issue, add a comment on it asking to be assigned, and a maintainer will assign it to you. This
  keeps two people from doing the same work twice. An issue is assigned to one person at a time. If an assignment shows no movement for
  two weeks, we may ask whether you are still on it and offer it to someone else.
- **Ask early.** If the issue leaves something open, ask in the issue before you write the code. We answer there, so the next person
  sees the answer too.
- **One issue per pull request.** Open the pull request against `main` and write `Refs #<issue>` in its description. A pull request may
  be a draft while you work.
- **Tests and docs come with the change.** Add tests that fail without your change and pass with it, and hostile-input tests for
  anything that reads a file or pasted data. Update the docs the change touches: the rows of `docs/file-format-parity.md` or
  `docs/parity-checklist.md` it moves, `docs/cli.md` for the command line, and the help topic with its rows in `help/tips.tsv` and
  `help/map.tsv` when you add or change a command, dialog or pane (`help/README.md`).
- **Checks.** Run `cargo fmt --check`, `cargo clippy --workspace --all-targets` and the tests of the crates you changed (`cargo nextest
  run -p <crate>`); `cargo xtask ci` runs every gate if you can. CI also runs on your pull request.
- **Sources.** Work from public documentation and public specifications, and say which in the pull request. You may reuse code
  from another open-source project when its licence allows it and fits DiaCraft's (MIT or Apache 2.0): add a row to
  `docs/provenance.md` and the project's notice to `NOTICE`, and say so in the pull request. Do not copy code from
  projects under the GPL, AGPL, LGPL or MPL, and do not add art you did not make or cannot show the licence of (`AGENTS.md`,
  "Clean-room" and "Assets"). The repository's name checks (`cargo xtask brands`) refuse some product names in code and docs;
  `AGENTS.md` says where they may appear.
- **How your work reaches a release.** DiaCraft's development line runs ahead of `main`, which mostly moves when a release is
  published. When we accept your pull request, we port it into the development line ourselves, keeping you as the author of your
  commits, and fix any conflicts on our side, so you do not need to rebase onto unreleased work. The pull request is closed, and the
  issue too, when the release that carries your work is published. The Excalidraw scene import (#33) is coming in this way.

## Send a change

- One change per pull request, with the tests that show it works; the template asks what changed, how it was tested, and the checklist
  of `AGENTS.md`.
- Every new asset needs a row in `ATTRIBUTION.md`, and every copied or adapted piece of code a row in `docs/provenance.md` and its
  licence notice in `NOTICE`.
- Update the docs your change touches (`AGENTS.md`, "Progress docs").
- Install the secret-scan hook once with `git config core.hooksPath .githooks`: it runs `gitleaks` on the commits a push would send and stops the push on a finding. The same scan with `gitleaks git` covers the whole history before a public export.
- Security problems: see [`SECURITY.md`](SECURITY.md).

## Licence

DiaCraft is offered under the MIT licence or the Apache License 2.0, at your option ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)). Unless you say otherwise, a contribution you submit is offered under the same two licences, with
no additional terms.
