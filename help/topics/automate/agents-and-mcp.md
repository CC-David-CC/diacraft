---
id: agents-and-mcp
title: Connect an AI agent over MCP
summary: Let an AI agent draw with DiaCraft through its MCP server, in a session of its own or in the window you see, and keep its files to the folders you choose.
keywords: ai, agent, assistant, mcp, model context protocol, server, llm, chat, automate, automation, tools, command_run, headless, connect, control, folders, roots, bundle, mcpb
description: Connect an AI agent to DiaCraft over MCP: let it draw in a session of its own or in the window you see, and keep the files it reads and writes to your folders.
---
DiaCraft has an MCP server, so an AI agent that speaks the Model Context Protocol can make and change drawings. The agent uses the same commands as the window. The server is part of the command line program: `diacraft-cli mcp`.

## Set up a client {#setup}

In your agent's MCP settings, add a server that talks over standard input and output, with the command `diacraft-cli` and the arguments `mcp` and `--headless`. Give the whole path to the program if your client cannot find it. A client that takes a list of servers in JSON has an entry like this:

```json
{"mcpServers": {"diacraft": {"command": "diacraft-cli", "args": ["mcp", "--headless"]}}}
```

Each release also offers the server as an MCP bundle (`.mcpb`), one for each system and processor. An app that installs MCP servers takes the file as it is. [Run DiaCraft from the command line](topic:use-diacraft-cli#install) says where `diacraft-cli` is.

## Two ways to work {#modes}

| Arguments | The agent works in | Its drawing |
|---|---|---|
| `mcp --headless` | A session of its own, with no window | Gone when the server ends, so have the agent save it to a file |
| `mcp --connect 127.0.0.1:7997` | The DiaCraft window you see | Your drawing: you watch every change as it happens |
| `mcp` | The window, if DiaCraft answers at port 7997; else a session of its own | As above |

To let an agent work in the window, start DiaCraft with its control channel on: `diacraft --control 7997`. See [Drive the window from a program](topic:control-channel). Ask the agent to look at the open drawing first, before it changes anything.

## What the agent can do {#tools}

The server offers six tools:

- `command_list` lists DiaCraft's commands, with what each takes and whether it can run now.
- `command_run` runs one command, and `command_batch` runs several as one step you can undo.
- `doc_inspect` describes the open drawing: its title and pages.
- `ui_inspect` and `ui_screenshot` look at the window, and need the window.

An agent can learn what DiaCraft does by searching DiaCraft's help: see [Ask for help from a program](topic:help-from-programs).

## Keep its files to your folders {#folders}

With no limits, the agent's commands can open and save any file you can. To keep them to folders you choose, add these arguments after `--headless`, each followed by a folder:

- `--automation-read-root` for the files it may open: drawings, stencils, templates and pictures.
- `--automation-write-root` for the files it may save, export and print to.

Once you give one of them, a kind you leave out grants nothing: a read folder alone lets the agent open files and never save one. A path outside the folders is refused in words, and the server tells the client which folders it has. For an agent working in the window, give the same arguments to `diacraft` after `--control 7997` instead.

> Run an agent with no folders only when you trust it with all your files. The control channel has no password: turn it on only while an agent drives the window.

## What an agent cannot do {#limits}

- An agent opens no web or mail address of a link. Only your click does, unless you start the window with `--automation-open-links`.
- An agent cannot say yes to deleting a file for good.
- A drawing an agent opens or saves is not put on your list of recent drawings.

The server's full reference is on DiaCraft's public repository: [The MCP server](https://github.com/intergrado/diacraft/blob/HEAD/docs/mcp.md).
