---
id: command-line
title: Convert drawings from the command line
summary: Use diacraft-cli to convert drawings and export pages without a window, and read what each run says.
keywords: command line, cli, terminal, convert, export, png, svg, pdf, batch, json, exit status, completions, man
path: guides/command-line
seo_title: Convert .vsdx and .drawio to PDF, SVG or .odg
description: Use diacraft-cli to convert a .vsdx, .drawio or .odg drawing to another type, or to export a page as PNG, SVG or PDF, with no window. Each run prints JSON.
h1: Convert drawings *from the command line*
---
Use `diacraft-cli convert` to write an editable drawing, or `diacraft-cli export` to make a picture of one page. Both work without opening a window.

## Make an editable copy {#editable-copy}

With `diacraft-cli` on your path, open a terminal in the directory containing your drawing. These examples use a file named `review.vsdx`. The destination extension selects the format, and the output path must differ from the input.

```sh
$ diacraft-cli convert review.vsdx --out review.diacraft
$ diacraft-cli convert review.diacraft --out handoff.odg
```

The first command makes a native working copy. The second reads that copy and writes an OpenDocument drawing. Check the result after each command. A drawing conversion uses the same format rules as Save As in the window.

## Export a page for sharing {#export-a-page}

```sh
$ diacraft-cli export review.diacraft --out review.png --dpi 144
{"bytes":63738,"format":"png","height":1224,"out":"review.png","page":{"id":1,"name":"Page-1"},"skipped":[],"width":1584}
$ diacraft-cli export review.diacraft --out review.svg --page 1
{"bytes":17035,"format":"svg","height":816,"out":"review.svg","page":{"id":1,"name":"Page-1"},"skipped":[],"width":1056}
```

Page numbers start at 1, and the first page that is not a background page is the default. Use `--dpi` to control the size of a PNG. Choose an output name ending in `.svg` or `.pdf` for vector output. A name ending in `.html` writes every page that is not a background page as one web page, and `--page` then writes that page alone; `--dpi` and `--transparent` are not for a web page.

## Read the result {#read-the-result}

A successful command prints a JSON object. For a conversion, check `warning_count` and `warnings`, each a class and what it means in words. For an export, `skipped` lists features that were omitted or approximated. This is what the two conversions above printed for the drawing on the home page.

```sh
$ diacraft-cli convert review.vsdx --out review.diacraft
{"bytes":20619,"carried":{"classes":[],"document_level":false,"macros":false,"objects":false,"signatures_stale":0},"checked":{"as_values":false,"classes":[],"done":true,"reason":null},"copied":0,"format":"diacraft","in":"vsdx","macros_dropped":0,"out":"review.diacraft","parts":null,"variant":"diacraft","warning_count":0,"warnings":[]}
$ diacraft-cli convert review.diacraft --out handoff.odg
{"bytes":13353,"carried":{"classes":["window settings","unknown parts","page data","document data"],"document_level":true,"macros":false,"objects":false,"signatures_stale":0},"checked":{"as_values":true,"classes":[],"done":true,"reason":null},"copied":null,"format":"odg","in":"diacraft","macros_dropped":0,"out":"handoff.odg","parts":null,"variant":"odg","warning_count":2,"warnings":[{"class":"text_format_not_written","words":"text formatting (the character and paragraph settings a style sheet gives the text) of 21 new shapes were not written to the file, which will be missing when it is opened again (the first is shape 1 on page 1): the .odg save has no attribute for it yet"},{"class":"style_links_not_written","words":"21 shapes of the drawing follow the style sheets of the drawing: the .odg holds their own values and not the links, so they follow no style sheet when the file is opened again (the drawing keeps them; save it as .diacraft to keep them in a file)"}]}
```

Exit status `1` means the operation failed. Status `2` means the command line needs correcting. Read standard error for the reason.

| Status | What it means | Standard error, for example |
|---|---|---|
| `0` | The command did what was asked and printed its JSON object. | Nothing |
| `1` | The operation failed. | `cannot read the drawing: there is no such file` |
| `2` | The command line needs correcting. Nothing ran. | `--out must end in .png, .svg, .pdf or .html: that says what to write` |

## Complete commands in your shell {#completions}

Press Tab to complete a command, an option, a value or a drawing’s name. The `.deb` and the `.rpm` install the completions of bash, zsh and fish and the manual pages for you. Elsewhere, have `diacraft-cli` write the script of your shell and load it, as here for bash.

```sh
$ diacraft-cli completions bash > ~/.local/share/bash-completion/completions/diacraft-cli
$ diacraft-cli man diacraft-cli-export | man -l -
```

The shells are `bash`, `zsh`, `fish`, `powershell` and `elvish`, and `--program diacraft` writes the script of the app’s own options. At a terminal, `diacraft-cli --help` is in colour; add `--color never`, or set `NO_COLOR`, for plain text.
