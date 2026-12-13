---
id: agents
title: Draw with an AI agent
summary: Connect an MCP client to diacraft-cli so that an agent can draw in its own session or edit the drawing on screen.
keywords: agent, ai, mcp, model context protocol, automation, headless, control port, commands
path: guides/agents
seo_title: Draw diagrams with an AI agent over MCP
description: Connect an MCP client, and an AI agent can create a diagram in a session of its own or edit the drawing open on your screen, using DiaCraft’s own commands.
h1: Draw with *an AI agent*
---
An agent can create a diagram in its own session or edit the drawing you see on screen. Connect an MCP client to `diacraft-cli` to give it access to DiaCraft’s drawing commands.

## Start a drawing in a headless session {#headless}

In your client’s Model Context Protocol (MCP) settings, add a server that communicates over standard input and output. Set its command to `diacraft-cli` and its two arguments to `mcp` and `--headless`. Use the full path to the executable if your client cannot find it. For clients with an `mcpServers` configuration, the entry looks like this.

```json
{
  "mcpServers": {
    "diacraft": {
      "command": "diacraft-cli",
      "args": ["mcp", "--headless"]
    }
  }
}
```

Give the agent a destination you can find again. For example, replace the path in this request with an unused filename in an existing folder.

> *A request for the agent* Create a blank drawing. Put two rectangles labelled Draft and Review side by side, connect Draft to Review, and save the drawing as `/path/to/review.diacraft`.

![Two rectangles side by side, labelled Draft and Review, joined by a straight connector with an arrowhead at Review.](site:sheet-two-steps)

*The drawing that request describes. This one was made with the commands an agent runs through `command_run` (`file.new`, `shape.drop`, `shape.set_text` and `connector.add`), and the picture is the part of the page with the shapes, from `diacraft-cli export`.*

The agent can use `command_list` to find commands and their parameters, and `command_run` to run them. A headless session ends with the server, so have the agent save the file before you close the client.

To keep the agent’s files to a folder of your choice, add `"--automation-read-root"` and `"--automation-write-root"` to the arguments, each followed by the folder. The agent’s commands then open files only from the first and save, export and print only into the second, a path outside is refused, and the server tells the client which folders it keeps to. Without them, the agent reaches any file you can.

## Work in the visible window {#visible-window}

Launch DiaCraft with its local control port enabled.

```sh
$ diacraft --control 7997
```

In the client configuration, replace the argument list with this one and restart the MCP server.

```json
"args": ["mcp", "--connect", "127.0.0.1:7997"]
```

Ask the agent to use `doc_inspect` to identify the open drawing before editing. Changes now appear in that window.

> **Keep in mind** The local control port has no password, so run the app in this mode only while using it. Start it with `--automation-read-root` and `--automation-write-root` after `--control 7997` to keep the files of its requests to those folders.
