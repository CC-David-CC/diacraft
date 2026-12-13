---
id: print-a-drawing
title: Print a drawing
summary: Print every page, the page on view, the part of it in view, the shapes selected or a range of pages, to a printer or as a PDF.
keywords: print, printer, pdf, pages, page range, current view, selection, custom print, copies, collated, uncollated, preview, paper
site: no
---
The Print view shows what a print puts on paper before anything is sent. Open it from the File view with Print, or press [Ctrl+P](key:Cmd+P). The settings are at the left and a preview of one sheet of paper is at the right.

## Choose what to print {#what}

The list under Settings chooses what the print holds:

| Choice | Prints |
|---|---|
| Print All Pages | Every page in the order of the page tabs, but not a background page on its own or a hidden page. This is the choice when the view opens. |
| Print Current Page | The page on view. |
| Current View | The part of the page on view that the window shows. Zoom in on the drawing first to print a part of a page. |
| Print Selection | The shapes selected, at their places on the page, with nothing else and no background page. It is greyed when nothing is selected. A shape inside a group prints with its group. |
| Custom Print | The pages from the number in Pages to the number in to, counted along the page tabs from 1. |

Pages and to are both 1 when the view opens. Changing either one chooses Custom Print. Raising Pages past to raises to with it, and neither goes past the number of pages the drawing has.

The preview follows the choice at once. Use the arrows under it, or [Page Down](key:PageDown) and [Page Up](key:PageUp), to see each sheet.

## Choose the printer and the copies {#printer}

1. Choose a printer in the Printer list, or Save as PDF to write what a printer would be given to a file.
2. Set Copies with its buttons.
3. With several copies, choose Collated to get each copy whole, one after the other (1,2,3 1,2,3), or Uncollated to get the copies of each sheet together (1,1,1 2,2,2).
4. Choose the two-sided setting and Color or Black and white.
5. Choose Print, or Save as PDF.

## Print headers and footers {#header-footer}

Choose **Edit Header & Footer** under Settings. Type text in the Left, Center or Right box of the header or the footer. Leave a box empty to print nothing there.

Use **Insert Field** beside a box to add the sheet number, the number of sheets in the job, the drawing page's name, the file name, the date or the time. DiaCraft fills them in when it prepares the print. The date and time are your computer's local ones, written the way your region writes them: in the United States 12/12/26 or Saturday, December 12, 2026, and 2:05:00 PM. Type &T for the hours and minutes on a 24-hour clock, such as 14:05. A drawing that is not saved yet prints the name Save would give it, such as Drawing1.diacraft. Type two ampersands to print a single ampersand; an ampersand followed by a letter that is not a field, or at the end of the text, prints nothing.

Set the shared font, size and colour. The two margins are distances in inches from the top and bottom edges of the sheet to the text, a quarter of an inch in a new drawing. If needed, the print reserves room for a line there without changing the page setup saved in the drawing. These settings belong to the whole drawing and appear on every printed sheet and in the print preview, not on the drawing canvas. **OK** keeps the changes; **Cancel** leaves them alone.

## What is not available yet {#not-yet}

These are shown but greyed, and their tips say why:

- **Add Printer...** in the Printer list: DiaCraft does not add printers. Add one in the system's settings, then choose Refresh.
- **Print to File** in the Printer list: not available yet. Save as PDF writes what a printer would be given.

## Paper and margins {#paper}

The paper and the way it is held belong to each page. The Print view shows them under Paper, and Page Setup... changes them. The margins and the print zoom belong to the page too, but Page Setup cannot change them yet: it shows them as the page holds them.

## Print from a program {#programs}

The command [file.print](cmd:file.print) writes the PDF a printer would be given, and [file.print_preview](cmd:file.print_preview) says what a print puts on paper. Both take `scope`: `all`, `current`, `view`, `selection` or `custom`, with the page, the part in view, the shapes or the first and last page that the scope needs. They never open the Print view. In the window, [print.set](cmd:print.set) makes the same choices as the controls. Read the stored text with [file.print_header_footer](cmd:file.print_header_footer), and edit it with [file.set_print_header_footer](cmd:file.set_print_header_footer).
