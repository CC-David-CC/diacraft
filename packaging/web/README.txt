DiaCraft @NAME@ for your own web server

DiaCraft is a free, open-source diagram editor. This is its browser version as a folder of plain files, to put on a web server of your own.
This is an early release: expect rough edges, and keep copies of drawings that matter to you.
Project page, documentation and bug reports: @REPO_URL@

What is in this folder
  index.html, start.js, manifest.json, diacraft.webmanifest, the .js, .css and .png files, parts/, assets/, snippets/
                                the editor: the page, the loader that starts it, the program in parts (parts/*.wasm), and the files it asks for later
  stencils/                     the stencils other than Basic Shapes and Basic Flowchart Shapes, one .diacraft-stencil file each: the editor
                                fetches one the first time a stencil is opened
  LICENSE-MIT, LICENSE-APACHE   the two licences DiaCraft is offered under; you may choose either
  NOTICE, ATTRIBUTION.md        credits, and where the pictures and fonts come from
  THIRD-PARTY-LICENSES-WEB.txt  the licence and notice texts of the libraries the browser version is built from (File, About,
                                Third-party licences shows the same text in the editor)

How to put it on a server
  1. Copy the files of this folder into a folder of your server. Any folder works, the root of a site or a path such as /tools/diacraft/: the page
     names each file by a path from its own address, and no file holds the address of a server.
  2. Open the address of that folder in a browser, with a slash at the end (https://your-server.example/tools/diacraft/). Most servers add the slash
     to an address without it; a page opened without it cannot find its files.
  Nothing runs on your server but the plain serving of files: it needs no PHP, no database and no other program, and no setting of its own.
  The stencils/ folder must be served with the app, beside index.html: without it the editor opens no stencil but the basic ones, and says
  for each other one that it could not be loaded. Copy it whole, and do not mix its files with those of another version: the editor checks
  each file's size and SHA-256 against its own list, and refuses a file of another version.
  Opening index.html from a disk (a file: address) does not work, because a browser does not let a page start its program from there.

What the server should send
  - .js files as JavaScript (text/javascript). A browser refuses a script of any other type, and every web server's own table of types has this one.
  - .wasm files as application/wasm. The page starts with any type here, because it hands the bytes to the browser itself, but the program is most of the
    download (the parts/ folder, 8 MiB at most in each part), and a server that compresses files by their type compresses it only if it is told this type.
  - HTTPS, or an address on localhost. A browser offers some features of a page only to one served over HTTPS or from localhost: writing to a file you
    choose, the clipboard, and opening the app in a window of its own. On a page served in another way, the loader still starts the program, and
    it checks each part by its length alone, because the browser has no function to check the part's SHA-256 there.
  - Nothing else is needed: no cross-origin isolation headers (the program uses no threads and no shared memory), no cookies and no CORS headers.
  A server may also send a content security policy for the page; the one of the web version at https://diacraft.app/ is
    default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self'; style-src 'self'; manifest-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'none'
  and the page runs under it. It may keep for a year each file whose name has a hash in it (the files of parts/, assets/ and stencils/, and the .js, .css and .png
  files at the root with a 16-digit hash in their names): a new version of the editor has new names for them. The other files are asked about on each visit.

What it sends
  No drawing and no usage data, to any address. Once it has loaded, the editor makes no request except for a few files of its own folder (the picture on the
  Home page, the list of licences, the help topics, a few illustrations, and the file of a stencil in stencils/ the first time a stencil other than the basic
  ones is opened). It sends nothing with those requests. A drawing you open is read by the page on your computer, and a file you save is made on your computer
  and handed to your browser. Settings are in your browser's local storage, for the address of the page.

Updating
  Replace the whole folder with the one of a later version. Do not mix the files of two versions.

Check your download against SHA256SUMS.txt on the release page:
  sha256sum --check --ignore-missing SHA256SUMS.txt
