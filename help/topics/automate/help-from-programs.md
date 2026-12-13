---
id: help-from-programs
title: Ask for help from a program
summary: How a script or an agent asks DiaCraft what it can do: search the commands and topics, read a topic, list the topics.
keywords: help, search, agent, script, command line, mcp, program, automate, query, topics, cli
site: no
---
DiaCraft's help answers programs too. The command line ([Run DiaCraft from the command line](topic:use-diacraft-cli)) and the MCP server ([Connect an AI agent over MCP](topic:agents-and-mcp)) run the same commands the window runs, and three of them read help. They need no drawing and no network connection, and they change nothing.

## Search {#search}

`help.search` takes your words and answers the commands and the topics that match them. Every word has to start a word of a command's name, menu or keywords, or of a topic.

A command is listed with its menu, its key and whether it can run now, with the reason when it cannot. The list holds the commands of the engine, not the commands that only the window has. A topic is listed with its title and a short summary.

```sh
diacraft-cli run --cmd help.search --params '{"query":"page size"}'
```

The answer holds at most ten of each. Ask for up to 50 with the `limit` value, and leave the topics out with `topics` set to false.

## Read a topic {#topic}

`help.topic` takes the id of a topic and answers its title, its summary, its text and where its links go. The text is written in the same simple form of Markdown that the help is written in.

```sh
diacraft-cli run --cmd help.topic --params '{"id":"use-help"}'
```

`help.topics` lists every topic with the section of the help home it is in.

## Over MCP {#mcp}

An agent that is connected to DiaCraft over MCP runs the same commands with the tool `command_run`. The server's own instructions name `help.search` and `help.topic`.

> Help is written in English.
