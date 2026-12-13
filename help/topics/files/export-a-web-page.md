---
id: export-a-web-page
title: Export the drawing as a web page
summary: Write every page of the drawing as one web page you can open in a browser, send by mail or put on a site, without changing the drawing.
keywords: export, web page, html, htm, publish, browser, share, website, links, shape data, pages, title, open in browser, svg, internet
description: Export a DiaCraft drawing as one web page with every page, working links and a table of shape data. The file needs no script and no other file.
---
Export as a web page writes the drawing as one file that opens in any browser. Each page is a section with its name, the shapes keep their links, and the file needs nothing else: no script, no folder of pictures, nothing fetched from anywhere. The drawing, its file and its unsaved changes stay as they were.

## Export a web page {#export}

1. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
2. In the Export dialog, choose **Web page (.html)** and give a name. A name that ends in .html or .htm is a web page.
3. On the **Save as Web Page** card, choose what to publish, then choose **OK**. **Cancel** writes nothing.

While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name. On the desktop, with **Open in browser after saving** ticked, the page then opens in your web browser. If the browser cannot be started, the window says so and the file stays where you saved it.

## The card {#card}

| Choice | What it does |
|---|---|
| **All**, **Current page**, **From** and **To** | Which pages go in the file. All is every page that is not a background page. From and To take the page numbers that the page tabs show. |
| **Page title** | The title of the page and its first heading. It starts as the drawing's name. |
| **Include shape data** | A closed **Shape data** table under each page that has shape data to show. Ticked at first. |
| **As text**, **As outlines** | As text, the letters stay text that you can select and find, in the face the drawing names. As outlines, they look the same on any computer. |
| **Open in browser after saving** | The desktop only. Ticked at first. |

The card keeps your choices, except the title, until you close DiaCraft.

## What is in the page {#what}

- A heading with the title and, when there is more than one page, a list of links to the pages.
- Each page as a picture that shrinks to fit the window, with its background pages behind it. The alt text of the page and its shapes stays for screen readers.
- Links. The default link of a shape works with a click when it goes to a web, FTP or mail address, to a page of this drawing or to a shape of it. Any other address is left out, and the shape is drawn without a link. See [Add hyperlinks](topic:add-hyperlinks).
- Under each page, the closed Shape data table with the shape, the label and the value of each row that is shown. Hidden rows, and the shapes on hidden layers, are left out. The browser's own Find searches the text and the table.

The page has no reports, no page of your own to put it in, no style sheet of your own and no other picture formats. It has no search box either, and a click on a shape shows no details: use the browser's Find and the table.

## More ways {#more}

The command line writes the same page, every page or one of them:

```sh
diacraft-cli export plan.diacraft --out plan.html
diacraft-cli export plan.diacraft --page 2 --out plan-page2.html
```

See [Convert drawings from the command line](topic:command-line#export-a-page).

In the browser version the page is downloaded, or written where you choose, as any export is. The card has no tick for opening it. See [Files in the browser version](topic:files-in-the-browser#export).
