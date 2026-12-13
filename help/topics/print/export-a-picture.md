---
id: export-a-picture
title: Export a page as a picture or a PDF
summary: Write the page on view as a PNG, SVG or PDF file, or the whole drawing as a .drawio diagram, without changing the drawing.
keywords: export, picture, image, png, svg, pdf, vector, raster, save as picture, page, share, publish, drawio, copy, resolution, dpi, transparent, outlines, web page, html
description: Export the page on view in DiaCraft as a PNG, SVG or PDF file, or the whole drawing as a .drawio diagram. The drawing and its own file stay as they were.
---
Export writes a copy of what you see, for people who do not use DiaCraft: a picture to put in a document, a web page or a message. The drawing, its file and its unsaved changes stay as they were.

## Export {#export}

1. Show the page you want to export.
2. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
3. In the Export dialog, choose a type, give a name, and choose **Save**.

A name typed with no ending is saved as a PNG picture. While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name.

## The types {#types}

| Type | What you get |
|---|---|
| PNG image (.png) | A picture of the page on view, at 96 pixels to the inch of paper, on white paper. |
| SVG drawing (.svg) | The page on view as lines and shapes that stay sharp at any size. Letters are text where the font allows it. Each shape keeps its alt text, and the page keeps its own. |
| PDF document (.pdf) | The page on view at the page's size, as lines and shapes. Letters are text you can select and search where the font allows it. Shadows, glows and other effects are drawn. |
| Web page (.html) | Every page as one web page that opens in a browser, with working links and a table of shape data. A card asks which pages and how. See [Export the drawing as a web page](topic:export-a-web-page). |
| The `.drawio` types | A copy of the whole drawing, every page, as a diagram, alone or inside an SVG or PNG picture. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams#export). |

A picture shows one page, the page on view, whole. To export another page, show it first. An export never writes the drawing's own file.

## When something is left out {#left-out}

A few things cannot always be drawn exactly in an export, such as an EMF or WMF picture that DiaCraft cannot read in full. Then the message says how many kinds of things on the page were left out or drawn approximately. The status bar's notes, when there are any, say what the drawing area cannot show either: see [Troubleshooting](topic:troubleshooting#looks).

## Replace a file {#replace}

When the name you chose is a file that is there already, the Export dialog asks before it replaces it. If DiaCraft adds the ending to a name you typed and a file of that name is there, DiaCraft asks: **Replace** or **Cancel**.

If an export cannot be written, the message says why. A file that was there stays as it was, and the drawing is not touched.

## Print to a PDF {#pdf}

A PDF made by Export holds the page at its own size, on one sheet. To get what a printer would put on paper, sheet by sheet, with the page's paper size and the print's settings, use Print and choose **Save as PDF** as the printer. See [Print a drawing](topic:print-a-drawing#printer).

## More choices from the command line {#command-line}

The window exports at one size and on white paper. The command line takes more choices: the page by its number, the pixels to the inch of a PNG, letters as outlines in an SVG or a PDF, and no white paper under the drawing.

```sh
diacraft-cli export plan.diacraft --page 2 --dpi 300 --out plan-page2.png
diacraft-cli export plan.diacraft --text outlines --transparent --out plan.svg
```

See [Run DiaCraft from the command line](topic:use-diacraft-cli#export).

In the browser version, the file is written where you choose, or downloaded: see [Files in the browser version](topic:files-in-the-browser#export).
