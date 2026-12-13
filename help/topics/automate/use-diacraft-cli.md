---
id: use-diacraft-cli
title: Run DiaCraft from the command line
summary: Use diacraft-cli to convert and export drawings, run DiaCraft's commands in a script, and set up shell completion, with no window.
keywords: command line, cli, diacraft-cli, terminal, shell, script, batch, convert, export, run, commands, json, automate, automation, completions, man, exit status, headless
description: diacraft-cli converts and exports drawings and runs DiaCraft's commands from a terminal or a script, with no window. See the commands, examples and exit codes.
---
`diacraft-cli` is DiaCraft's command line. It runs the same commands as the window, with no window, so a script or a terminal can convert drawings, export pictures and build drawings step by step. It comes with the desktop app.

## Where to find it {#install}

- **Windows:** the installer puts `diacraft-cli` on your PATH. In the zip it is `diacraft-cli.exe`, beside `diacraft.exe`.
- **Linux:** the `.deb` and `.rpm` packages install it for every user. In the tarball it is beside `diacraft`, and the AppImage runs it with `--cli`.
- **A Mac:** it is in the download beside the app. Copy it to `/usr/local/bin` to run it from any terminal.

The browser version has no command line.

Run `diacraft-cli --help` for the whole list of commands and options, and `diacraft-cli --version` for the version.

## Convert a drawing {#convert}

`convert` writes a drawing as another type, chosen by the ending of `--out`. It is a Save As without the window: the same types, the same rules and the same refusals.

```sh
diacraft-cli convert review.vsdx --out review.diacraft
diacraft-cli convert review.diacraft --out handoff.odg
diacraft-cli convert flow.drawio --out flow.diacraft
```

`--drop-macros` leaves a macro project out of a type that cannot hold one. The file written is never the file read.

## Export a page {#export}

`export` writes one page as a PNG, SVG or PDF file, chosen by the ending of `--out`.

```sh
diacraft-cli export review.diacraft --out review.png --dpi 144
diacraft-cli export review.diacraft --page 2 --out page2.svg
```

`--page` counts from 1, and page 1 is the first page that is not a background page. `--dpi` sets the pixels to the inch of a PNG (96 at first). `--text outlines` writes letters as shapes in an SVG or a PDF, and `--transparent` leaves out the white paper.

## Run commands {#run}

`run` runs DiaCraft's commands in order, in a session of its own, and prints one line of JSON for each. Start with `file.new` or `file.open`:

```sh
diacraft-cli run --cmd file.new --cmd shape.drop --params '{"master":"rectangle","page":1,"x":3,"y":3}' --cmd file.save_as --params '{"path":"box.diacraft"}'
```

`--commands steps.jsonl` reads the steps from a file, one JSON object a line, and `--commands -` reads them from standard input. `diacraft-cli commands` lists every command with its parameters, and whether it can run now. The commands that read DiaCraft's help are in [Ask for help from a program](topic:help-from-programs).

## Read the result {#result}

Each command prints JSON on standard output, and nothing else goes there. Messages for people and the log go to standard error.

| Exit status | Means |
|---|---|
| 0 | It did what was asked. |
| 1 | A step failed, or a file could not be read or written. Standard error says why. |
| 2 | The command line needs correcting. Nothing ran. |

A convert prints what the new file keeps in DiaCraft's own way and its warnings. An export prints what the page left out or drew approximately. See [Save in another format](topic:save-across-formats).

## Your settings {#settings}

`run` and `mcp` read and save your DiaCraft settings, as the window does. Set `DIACRAFT_NO_PREFS` to leave them alone, as a script usually should. `DIACRAFT_CONFIG_DIR` names another folder for them.

## Completion and manual pages {#completions}

`diacraft-cli completions` writes the completion script of your shell (`bash`, `zsh`, `fish`, `powershell` or `elvish`), and `diacraft-cli man` writes the manual pages. The `.deb` and `.rpm` packages install both.

```sh
diacraft-cli completions bash > ~/.local/share/bash-completion/completions/diacraft-cli
diacraft-cli man diacraft-cli-export | man -l -
```

## More {#more}

`diacraft-cli mcp` lets an AI agent use DiaCraft: see [Connect an AI agent over MCP](topic:agents-and-mcp). The command line's full reference is on DiaCraft's public repository: [The command line](https://github.com/intergrado/diacraft/blob/HEAD/docs/cli.md), with every command in [Editing commands](https://github.com/intergrado/diacraft/blob/HEAD/docs/editing-commands.md).
