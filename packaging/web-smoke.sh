#!/usr/bin/env bash
# Tries the web download: the zip that `packaging/package.sh web` made, put in a folder of a plain file server, as a person who hosts the web version would put it.
#
#   packaging/web-smoke.sh [--no-browser] [--wasm-type TYPE] ZIP WORK_DIR
#
#   ZIP         diacraft-NAME-web.zip.
#   WORK_DIR    a folder that is not there yet, or is empty: the zip is unpacked in WORK_DIR/site/tools/diacraft, which is the folder served at /tools/diacraft/ (a path that
#               is not the root of the site, so that a file named from the root is a request the server answers with 404, and is seen), and the logs are written beside it.
#               Put it on the disk, not in a RAM-backed /tmp.
#   --no-browser   Stop after the checks of the files and of every request the loader makes, which `curl` sends: what a release job can do on any runner. Without it, a
#                  headless Chrome or Chromium (CHROME names the program; else google-chrome, chromium and the like) loads the page from the server, over the DevTools
#                  protocol, and waits until the program has drawn its first frame.
#   --wasm-type TYPE   the type the server sends for `.wasm` (application/wasm by default); `application/octet-stream` shows that the page does not need it.
#
# What it holds: the zip's files are the app's and the README and licences, with nothing of the project's own host; the page and every file the loader names (`manifest.json`: the
# glue, the parts of the program, the data) are answered 200 from the folder, with the types a browser needs (script files as JavaScript); nothing is asked of the root of the site
# or of any path outside the folder, and no request is answered with anything but 200 (or 304 for a file the browser asks about again); and (with the browser) the program starts and draws, and says no refusal in words.
# The stencil files: the zip's `stencils/` holds exactly the files the stencil index names, by count, size and SHA-256 (packaging/stencils.sh; the repository's
# index, or the folder DIACRAFT_STENCIL_INDEX names); the smallest of them is answered 200 from the folder with the bytes the index gives; and one that is not on the server is answered 404, which
# the app tells a person as "<stencil> could not be loaded: the server answered 404." (the engine's words for that answer). With the browser, the page itself fetches the same two from its own
# address, and reads the same status, size and SHA-256.
# The server is `python3`'s own, on 127.0.0.1 and a port the system chooses; it and the browser are stopped by their process numbers when the script ends. No window is opened: the
# browser is headless, with a profile of its own in WORK_DIR.
#
# Exit status: 0 when every check passed. The last lines name what failed.
set -euo pipefail

script=web-smoke.sh
# shellcheck source=packaging/common.sh
source "$(dirname "$0")/common.sh"

browser=yes
wasm_type=application/wasm
while [ $# -gt 0 ]; do
    case $1 in
    --no-browser)
        browser=no
        shift
        ;;
    --wasm-type)
        [ $# -ge 2 ] || die "--wasm-type needs a type"
        wasm_type=$2
        case $wasm_type in *[!A-Za-z0-9./+-]*) die "--wasm-type: not a type: '$wasm_type'" ;; esac
        shift 2
        ;;
    -*) die "unknown option $1" ;;
    *) break ;;
    esac
done
[ $# -eq 2 ] || die "usage: web-smoke.sh [--no-browser] [--wasm-type TYPE] ZIP WORK_DIR"
zip=$1
work=$2
[ -f "$zip" ] || die "no such file: $zip"
zip=$(cd "$(dirname "$zip")" && pwd)/$(basename "$zip")
if [ -d "$work" ]; then
    [ -z "$(ls -A "$work")" ] || die "$work is not empty"
fi
mkdir -p "$work"
work=$(cd "$work" && pwd)
for tool in unzip python3 curl; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed: this check runs it"
done

failures=0
pass() { echo "web-smoke: ok: $*"; }
fail() {
    echo "web-smoke: FAILED: $*" >&2
    failures=$((failures + 1))
}

server_pid=""
browser_pid=""
cleanup() {
    # By number, and only the two this script started.
    if [ -n "$browser_pid" ]; then kill "$browser_pid" 2>/dev/null || true; fi
    if [ -n "$server_pid" ]; then kill "$server_pid" 2>/dev/null || true; fi
}
trap cleanup EXIT

# 1. The zip: one folder, diacraft-NAME-web, holding the app and the README and the licences; none of the files of the project's own host.
mkdir -p "$work/unpacked" "$work/site/tools" "$work/log"
unzip -q "$zip" -d "$work/unpacked"
tops=$(ls "$work/unpacked")
case $tops in
diacraft-*-web) ;;
*) die "the zip holds '$tops', and not one folder named diacraft-NAME-web" ;;
esac
mv "$work/unpacked/$tops" "$work/site/tools/diacraft"
app=$work/site/tools/diacraft
for f in index.html start.js manifest.json diacraft.webmanifest README.txt LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md THIRD-PARTY-LICENSES-WEB.txt; do
    if [ -s "$app/$f" ]; then pass "$f is in the zip"; else fail "$f is not in the zip, or is empty"; fi
done
for f in _headers .well-known robots.txt sitemap.xml social.jpg; do
    if [ -e "$app/$f" ]; then fail "$f is in the zip: it is a file of the project's own site"; else pass "no $f in the zip"; fi
done
# The stencil files the page fetches: exactly the files the index names, each of its size and SHA-256 (in a shell of its own, since the check stops at what it finds).
stencil_list=$(stencil_index_files) || die "the stencil index could not be read"
stencil_count=$(printf '%s\n' "$stencil_list" | wc -l | tr -d ' ')
if said=$(stencil_hint="the zip is the folder cargo xtask site --web made, and that puts them in it" check_stencils "$app/stencils" "the zip" 2>&1); then
    pass "stencils/ holds the $stencil_count files the stencil index names, each of its size and SHA-256"
else
    fail "${said#*: }"
fi
# The smallest stencil file is the one asked for, and the next is the one taken away (a deploy that left it out): NAME TAB SIZE TAB SHA-256.
by_size=$(printf '%s\n' "$stencil_list" | LC_ALL=C sort -t "$(printf '\t')" -k2,2n -k1,1)
asked=$(printf '%s\n' "$by_size" | sed -n 1p)
gone=$(printf '%s\n' "$by_size" | sed -n 2p)
asked_name=$(printf '%s' "$asked" | cut -f1)
asked_size=$(printf '%s' "$asked" | cut -f2)
asked_sha=$(printf '%s' "$asked" | cut -f3)
gone_name=$(printf '%s' "$gone" | cut -f1)
[ -n "$gone_name" ] || gone_name=missing.0000000000000000.diacraft-stencil
# The title the index gives the stencil of a file (the `title=` of its `stencil` line, or of its `bundled` line for the clip art files), which the app's words name.
stencil_title() { # stencil_title FILE_NAME
    local id=${1%%.*} title=""
    if [ -f "$(stencil_index_dir)/$id.tsv" ]; then
        title=$(awk -F'\t' '$1 == "stencil" || $1 == "bundled" { for (i = 3; i <= NF; i++) if (substr($i, 1, 6) == "title=") { print substr($i, 7); exit } }' "$(stencil_index_dir)/$id.tsv")
    fi
    printf '%s\n' "${title:-$id}"
}
# The SHA-256 of a file, in lower-case hexadecimal.
digest_of() { # digest_of FILE
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum -- "$1" | awk '{ print $1 }'
    else
        shasum -a 256 -- "$1" | awk '{ print $1 }'
    fi
}
# The manifest the loader reads: the glue, the parts of the program, and the data.
files=$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print(m["glue"])
for part in m["module"]["parts"]:
    print(part["file"])
for entry in m.get("assets", {}).values():
    print(entry["file"])
' "$app/manifest.json") || die "manifest.json is not the loader's list of files"
[ -n "$files" ] || die "manifest.json names no file"

# 2. The server: python's own, from WORK_DIR/site, so that /tools/diacraft/ is the folder and the root of the site holds nothing.
python3 -I -c '
import functools, http.server, sys
root, wasm_type, logfile = sys.argv[1:4]
TYPES = {".js": "text/javascript", ".mjs": "text/javascript", ".wasm": wasm_type, ".json": "application/json", ".webmanifest": "application/manifest+json",
         ".html": "text/html; charset=utf-8", ".css": "text/css", ".png": "image/png", ".jpg": "image/jpeg", ".txt": "text/plain; charset=utf-8",
         ".md": "text/markdown; charset=utf-8"}
class Handler(http.server.SimpleHTTPRequestHandler):
    def guess_type(self, path):
        for extension, kind in TYPES.items():
            if path.endswith(extension):
                return kind
        return "application/octet-stream"
    def log_request(self, code="-", size="-"):
        with open(logfile, "a") as log:
            log.write("%s %s %s\n" % (self.command, self.path, code))
    def log_message(self, *args):
        pass
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=root))
print(server.server_address[1], flush=True)
server.serve_forever()
' "$work/site" "$wasm_type" "$work/log/requests.txt" >"$work/log/port.txt" 2>"$work/log/server.err" &
server_pid=$!
port=""
for _ in $(seq 1 50); do
    port=$(sed -n 1p "$work/log/port.txt" 2>/dev/null || true)
    [ -n "$port" ] && break
    kill -0 "$server_pid" 2>/dev/null || die "the file server did not start: $(cat "$work/log/server.err")"
    sleep 0.2
done
[ -n "$port" ] || die "the file server did not say its port"
base=http://127.0.0.1:$port
echo "web-smoke: serving $work/site at $base/ (.wasm as $wasm_type)"
: >"$work/log/requests.txt"

# 3. Every file the page and the loader name, fetched from the folder: 200, and a type a browser accepts. (With a browser these are fetched again, by the page.)
expect() { # expect PATH TYPE-PREFIX: the answer's status is 200 and its type starts with the prefix
    local got status type
    got=$(curl -q -sS -o /dev/null --max-time 60 -w '%{http_code} %{content_type}' "$base$1") || {
        fail "$1: curl could not fetch it"
        return
    }
    status=${got%% *}
    type=${got#* }
    if [ "$status" = 200 ] && [ "${type#"$2"}" != "$type" ]; then pass "$1 answered 200, $type"; else fail "$1 answered $got (wanted 200, $2...)"; fi
}
expect /tools/diacraft/ text/html
expect /tools/diacraft/index.html text/html
expect /tools/diacraft/start.js text/javascript
expect /tools/diacraft/manifest.json application/json
expect /tools/diacraft/diacraft.webmanifest application/manifest+json
while IFS= read -r file; do
    case $file in
    *.js) expect "/tools/diacraft/$file" text/javascript ;;
    *.wasm) expect "/tools/diacraft/$file" "$wasm_type" ;;
    *.png) expect "/tools/diacraft/$file" image/png ;;
    *.txt) expect "/tools/diacraft/$file" text/plain ;;
    # The help topics the Help pane fetches (`help-en`): the page reads them as bytes, whatever type the server gives.
    *.md) expect "/tools/diacraft/$file" text/markdown ;;
    *) fail "manifest.json names $file, a kind of file this check does not know" ;;
    esac
done <<EOF
$files
EOF
# The page names no file from the root of the site, and the root holds nothing: a path from the root would be a 404 here, and is a request the log shows.
if grep -Eq '(href|src)="/' "$app/index.html"; then fail "index.html names a file by a path from the root of the site"; else pass "index.html names no file from the root of the site"; fi
got=$(curl -q -sS -o /dev/null --max-time 20 -w '%{http_code}' "$base/manifest.json")
if [ "$got" = 404 ]; then pass "the root of the site holds nothing (/manifest.json answered 404)"; else fail "/manifest.json answered $got: the root of the site must hold nothing"; fi
# A stencil file, as the page asks for it from a folder of a server: 200, and the bytes the index gives.
got=$(curl -q -sS -o "$work/log/stencil.bin" --max-time 60 -w '%{http_code}' "$base/tools/diacraft/stencils/$asked_name" || true)
if [ "$got" != 200 ]; then
    fail "/tools/diacraft/stencils/$asked_name answered $got (wanted 200): the page could not open that stencil"
elif [ "$(wc -c <"$work/log/stencil.bin" | tr -d ' ')" != "$asked_size" ] || [ "$(digest_of "$work/log/stencil.bin")" != "$asked_sha" ]; then
    fail "/tools/diacraft/stencils/$asked_name answered 200 with bytes that are not the ones the stencil index gives ($asked_size bytes, SHA-256 $asked_sha)"
else
    pass "/tools/diacraft/stencils/$asked_name answered 200 with the $asked_size bytes and the SHA-256 the stencil index gives"
fi
# A stencil file that is not on the server (taken out for the request, and put back): 404, which the app tells in words, and not a page answered 200.
gone_path=$app/stencils/$gone_name
moved=""
if [ -f "$gone_path" ]; then
    mv "$gone_path" "$work/log/$gone_name"
    moved=yes
fi
got=$(curl -q -sS -o /dev/null --max-time 20 -w '%{http_code}' "$base/tools/diacraft/stencils/$gone_name" || true)
if [ -n "$moved" ]; then mv "$work/log/$gone_name" "$gone_path"; fi
if [ "$got" = 404 ]; then
    pass "/tools/diacraft/stencils/$gone_name, not on the server, answered 404, which the app tells as \"$(stencil_title "$gone_name") could not be loaded: the server answered 404.\""
else
    fail "/tools/diacraft/stencils/$gone_name, not on the server, answered $got (wanted 404, which the app tells in words)"
fi
# The web app manifest names the folder, and not the root: a copy at any path is the app, and not the site.
if python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
sys.exit(0 if m.get("start_url") == "./" and m.get("scope") == "./" and "id" not in m else 1)
' "$app/diacraft.webmanifest"; then pass "the web app manifest starts at ./ and has the scope ./ and no id"; else fail "the web app manifest does not start at ./ with the scope ./ and no id"; fi

# 4. A browser: headless, loads the page from the folder and waits for the program's first frame.
if [ "$browser" = yes ]; then
    chrome=${CHROME:-}
    if [ -z "$chrome" ]; then
        for candidate in google-chrome google-chrome-stable chromium chromium-browser chrome; do
            if command -v "$candidate" >/dev/null 2>&1; then
                chrome=$candidate
                break
            fi
        done
    fi
    [ -n "$chrome" ] || die "no Chrome or Chromium was found: install one, name it in CHROME, or run with --no-browser"
    : >"$work/log/requests.txt"
    # Headless, software graphics (the web version falls back to WebGL 2, which SwiftShader gives a machine with no graphics card), a profile of its own, DevTools on a port it chooses.
    # shellcheck disable=SC2086 # CHROME_ARGS is a list of arguments, split at spaces
    "$chrome" --headless=new --remote-debugging-port=0 --user-data-dir="$work/profile" --no-first-run --no-default-browser-check --disable-extensions --disable-dev-shm-usage \
        --hide-scrollbars --enable-unsafe-swiftshader --use-angle=swiftshader --ignore-gpu-blocklist ${CHROME_ARGS:-} about:blank >"$work/log/chrome.out" 2>&1 &
    browser_pid=$!
    # A name of the shape of a stencil file that no index names: the page's request for it is answered 404.
    browser_gone=missing.0000000000000000.diacraft-stencil
    if python3 -I - "$work/profile" "$base/tools/diacraft/" "$work/log/first-frame.png" "$asked_name" "$asked_size" "$asked_sha" "$browser_gone" <<'PY'
import base64, json, os, socket, struct, sys, time, urllib.request

profile, url, picture, stencil_name, stencil_size, stencil_sha, gone_name = sys.argv[1:8]
# How long the program has to draw: a software-rendered browser compiles tens of megabytes of WebAssembly and starts the graphics.
DEADLINE = 240

def fail(text):
    print("web-smoke: FAILED: " + text, file=sys.stderr)
    sys.exit(1)

# The browser writes the port of its DevTools server in its profile.
port = None
for _ in range(300):
    try:
        port = int(open(os.path.join(profile, "DevToolsActivePort")).read().split()[0])
        break
    except (OSError, ValueError, IndexError):
        time.sleep(0.1)
if port is None:
    fail("the browser did not write its DevTools port")

def targets():
    with urllib.request.urlopen("http://127.0.0.1:%d/json/list" % port, timeout=20) as answer:
        return json.load(answer)

page = None
for _ in range(100):
    page = next((t for t in targets() if t.get("type") == "page"), None)
    if page:
        break
    time.sleep(0.1)
if not page:
    fail("the browser has no page")

# One WebSocket (RFC 6455, the client's side) to a browser this script started, on the loopback address: the handshake, masked text frames out, text frames in.
sock = socket.create_connection(("127.0.0.1", port), timeout=60)
path = page["webSocketDebuggerUrl"].split(str(port), 1)[1]
key = base64.b64encode(os.urandom(16)).decode()
sock.sendall(("GET %s HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: %s\r\nSec-WebSocket-Version: 13\r\n\r\n" % (path, port, key)).encode())
head = b""
while not head.endswith(b"\r\n\r\n"):
    chunk = sock.recv(1)
    if not chunk:
        fail("the browser closed the connection")
    head += chunk
if b" 101 " not in head.split(b"\r\n")[0]:
    fail("the browser did not open the WebSocket")

def read_exactly(n):
    data = b""
    while len(data) < n:
        chunk = sock.recv(n - len(data))
        if not chunk:
            fail("the browser closed the connection")
        data += chunk
    return data

def send(message):
    data = json.dumps(message).encode()
    mask = os.urandom(4)
    n = len(data)
    if n < 126:
        header = bytes([0x81, 0x80 | n])
    elif n < 65536:
        header = bytes([0x81, 0x80 | 126]) + struct.pack(">H", n)
    else:
        header = bytes([0x81, 0x80 | 127]) + struct.pack(">Q", n)
    sock.sendall(header + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data)))

def receive():
    message = b""
    while True:
        first, second = read_exactly(2)
        n = second & 0x7F
        if n == 126:
            n = struct.unpack(">H", read_exactly(2))[0]
        elif n == 127:
            n = struct.unpack(">Q", read_exactly(8))[0]
        if n > 16 * 1024 * 1024:
            fail("the browser sent a message of %d bytes" % n)
        data = read_exactly(n)
        opcode = first & 0x0F
        if opcode in (0x8,):
            fail("the browser closed the connection")
        if opcode in (0x9, 0xA):
            continue
        message += data
        if first & 0x80:
            return json.loads(message)

ident = 0
problems = []
def call(method, params=None):
    global ident
    ident += 1
    send({"id": ident, "method": method, "params": params or {}})
    while True:
        message = receive()
        if message.get("id") == ident:
            if "error" in message:
                fail("%s: %s" % (method, message["error"]))
            return message.get("result", {})
        # Events: what the page reports of itself.
        event = message.get("method")
        if event == "Runtime.exceptionThrown":
            problems.append(message["params"]["exceptionDetails"].get("text", "an exception"))
        elif event == "Runtime.consoleAPICalled" and message["params"].get("type") == "error":
            problems.append(" ".join(str(a.get("value", a.get("description", ""))) for a in message["params"].get("args", [])))

call("Runtime.enable")
call("Page.enable")
call("Page.navigate", {"url": url})
look = """JSON.stringify({
  loading: !!document.getElementById('diacraft_loading'),
  status: (document.getElementById('diacraft_status') || {}).textContent || null,
  started: typeof window.wasmBindings !== 'undefined',
  canvas: (function (c) { return c ? [c.width, c.height] : null; })(document.getElementById('diacraft_canvas')),
  address: location.href
})"""
state = {}
start = time.time()
while time.time() - start < DEADLINE:
    answer = call("Runtime.evaluate", {"expression": look, "returnByValue": True})
    value = answer.get("result", {}).get("value")
    if value:
        state = json.loads(value)
        if state["status"] and state["status"].startswith("DiaCraft could not start"):
            fail("the page says: %s" % state["status"])
        if state["started"] and not state["loading"]:
            print("web-smoke: ok: the program started and drew its first frame from %s after %.0f s (canvas %dx%d)" % (state["address"], time.time() - start, state["canvas"][0], state["canvas"][1]))
            # A picture of the page, to look at: a few frames later, when the window has drawn its start view.
            time.sleep(3)
            shot = call("Page.captureScreenshot", {"format": "png"})
            with open(picture, "wb") as out:
                out.write(base64.b64decode(shot["data"]))
            print("web-smoke: the page as the browser drew it is in " + picture)
            # The page fetches a stencil file from its own folder, as it does the first time a stencil is opened, and one that is not there.
            probe = """(async () => {
  const got = await fetch('./stencils/%s');
  const bytes = await got.arrayBuffer();
  let sha256 = null;
  if (crypto.subtle) {
    const digest = await crypto.subtle.digest('SHA-256', bytes);
    sha256 = Array.from(new Uint8Array(digest)).map((b) => b.toString(16).padStart(2, '0')).join('');
  }
  const gone = await fetch('./stencils/%s');
  return JSON.stringify({ status: got.status, bytes: bytes.byteLength, sha256: sha256, gone: gone.status });
})()""" % (stencil_name, gone_name)
            answer = call("Runtime.evaluate", {"expression": probe, "awaitPromise": True, "returnByValue": True})
            seen = json.loads(answer.get("result", {}).get("value") or "{}")
            if seen.get("status") != 200 or str(seen.get("bytes")) != stencil_size or seen.get("sha256") not in (stencil_sha, None):
                fail("the page fetched ./stencils/%s and got %s" % (stencil_name, seen))
            if seen.get("gone") != 404:
                fail("the page fetched ./stencils/%s, which is not there, and got %s (wanted 404)" % (gone_name, seen.get("gone")))
            print("web-smoke: ok: the page fetched ./stencils/%s from its own folder: 200, %s bytes, SHA-256 %s; and ./stencils/%s: 404" % (stencil_name, seen.get("bytes"), "as the index gives" if seen.get("sha256") else "not checked (no crypto.subtle)", gone_name))
            for problem in problems:
                print("web-smoke: note: the page reported: " + problem[:300])
            sys.exit(0)
    time.sleep(1)
fail("the program had not drawn its first frame after %d s (the page said %s; started: %s)%s" % (DEADLINE, state.get("status"), state.get("started"), "; the page reported: " + "; ".join(problems)[:600] if problems else ""))
PY
    then pass "the browser loaded the page from /tools/diacraft/"; else fail "the browser did not load the page from /tools/diacraft/"; fi
    kill "$browser_pid" 2>/dev/null || true
    browser_pid=""
fi

# 5. What the server was asked, from the browser's own requests as well as curl's: every one under the folder, and every one answered 200.
if [ "$browser" = yes ]; then
    sleep 1
    total=$(wc -l <"$work/log/requests.txt" | tr -d ' ')
    outside=$(grep -v ' /tools/diacraft/' "$work/log/requests.txt" || true)
    # A file the browser has already, which it asks about again, is answered 304: it was answered 200 before.
    # The page's own request for a stencil file that is not there is answered 404, as it must be.
    refused=$(grep -v -e ' 200$' -e ' 304$' "$work/log/requests.txt" | grep -v -x -F "GET /tools/diacraft/stencils/$browser_gone 404" || true)
    if [ -n "$outside" ]; then fail "requests for paths outside the folder: $(echo "$outside" | tr '\n' ';')"; else pass "all $total requests of the browser are for paths under /tools/diacraft/"; fi
    if [ -n "$refused" ]; then fail "requests that were not answered 200: $(echo "$refused" | tr '\n' ';')"; else pass "all $total requests of the browser were answered 200"; fi
    for needed in "GET /tools/diacraft/ 200" "GET /tools/diacraft/start.js 200" "GET /tools/diacraft/manifest.json 200"; do
        if grep -qxF "$needed" "$work/log/requests.txt"; then pass "the browser asked: $needed"; else fail "the browser did not ask: $needed"; fi
    done
    while IFS= read -r file; do
        case $file in
        *.js | *.wasm)
            if grep -qxF "GET /tools/diacraft/$file 200" "$work/log/requests.txt"; then pass "the browser asked: GET /tools/diacraft/$file 200"; else fail "the browser did not ask: GET /tools/diacraft/$file 200"; fi
            ;;
        esac
    done <<EOF
$files
EOF
fi

if [ "$failures" -eq 0 ]; then
    echo "web-smoke: every check passed"
else
    echo "web-smoke: $failures check(s) failed (logs in $work/log)" >&2
    exit 1
fi
