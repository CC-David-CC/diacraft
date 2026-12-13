#!/bin/sh
# Installs DiaCraft for the current user from the folder this script is in: the two programs in ~/.local/bin, the launcher entry and the icon
# under ~/.local/share, so that DiaCraft shows in the application menu, the stencil files under ~/.local/share/diacraft/stencils (where a program of ~/.local/bin looks for
# them: the folder `../share/diacraft/stencils` beside its own), and the licences under ~/.local/share/doc/diacraft. Needs no administrator rights.
#
#   ./install.sh              install
#   ./install.sh --uninstall  remove what an install put there
#
# PREFIX (default ~/.local) is the folder the files go under.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
id=app.diacraft
bin=$prefix/bin
entry=$prefix/share/applications/$id.desktop
icon=$prefix/share/icons/hicolor/256x256/apps/$id.png
docs=$prefix/share/doc/diacraft
# The stencil files of the download (`stencils/` in the folder this script is in), each named with the digest of its bytes: a newer download's files have other names, so an install
# takes away the stencil files that are there already before it puts its own in, and the files this folder holds are no other than DiaCraft's.
stencil_suffix=.diacraft-stencil
stencils=$prefix/share/diacraft/stencils
# The licence files of the download: the two licences DiaCraft is offered under, the credits and attributions, and the licences of the crates it is built from.
licences="LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md THIRD-PARTY-LICENSES.txt"

# Keep the list of owned resources explicit, so uninstall cannot delete somebody else's MIME types or theme icons.
document_paths() {
    echo "mime/packages/app.diacraft.xml"
    for size in 48 128; do
        for type in diacraft vsdx vssx vstx odg; do
            echo "icons/hicolor/${size}x${size}/mimetypes/app.diacraft-$type.png"
        done
    done
}
# Takes away the stencil files of the stencils folder, and nothing else in it.
remove_stencils() {
    for f in "$stencils"/*"$stencil_suffix"; do
        # A pattern that matches nothing stays as it is.
        if [ -e "$f" ]; then
            rm -f "$f"
        fi
    done
}
refresh_caches() {
    # Refresh the desktop's caches when it has the tools; the menu entry also shows up without them, at the next login.
    if command -v update-mime-database >/dev/null 2>&1; then
        update-mime-database "$prefix/share/mime" >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$bin/diacraft" "$bin/diacraft-cli" "$entry" "$icon"
    for f in $(document_paths); do
        rm -f "$prefix/share/$f"
    done
    refresh_caches
    for f in $licences; do
        rm -f "$docs/$f"
    done
    remove_stencils
    # Only if it is empty: a folder that holds something else stays.
    rmdir "$docs" 2>/dev/null || true
    rmdir "$stencils" "$prefix/share/diacraft" 2>/dev/null || true
    echo "DiaCraft removed from $prefix"
    exit 0
fi
if [ $# -ne 0 ]; then
    echo "usage: install.sh [--uninstall]" >&2
    exit 2
fi

for f in diacraft diacraft-cli "$id.desktop" "$id.png" $licences; do
    if [ ! -f "$here/$f" ]; then
        echo "install.sh: $here/$f is missing: run this script from the unpacked folder" >&2
        exit 1
    fi
done

for f in $(document_paths); do
    [ -f "$here/documents/$f" ] || { echo "install.sh: missing documents/$f" >&2; exit 1; }
done
# The stencil files: the folder and at least one file in it, looked at before anything is put in place.
[ -d "$here/stencils" ] || { echo "install.sh: $here/stencils is missing: run this script from the unpacked folder" >&2; exit 1; }
found=
for f in "$here/stencils"/*"$stencil_suffix"; do
    if [ -e "$f" ]; then
        found=yes
    fi
done
[ -n "$found" ] || { echo "install.sh: $here/stencils holds no stencil file: run this script from the unpacked folder" >&2; exit 1; }
for f in $(document_paths); do
    install -Dm644 "$here/documents/$f" "$prefix/share/$f"
done

mkdir -p "$bin" "$prefix/share/applications" "$prefix/share/icons/hicolor/256x256/apps" "$docs" "$stencils"
cp "$here/diacraft" "$here/diacraft-cli" "$bin/"
chmod 755 "$bin/diacraft" "$bin/diacraft-cli"
remove_stencils
cp "$here/stencils"/*"$stencil_suffix" "$stencils/"
chmod 644 "$stencils"/*"$stencil_suffix"
cp "$here/$id.png" "$icon"
for f in $licences; do
    cp "$here/$f" "$docs/$f"
    chmod 644 "$docs/$f"
done
# The entry starts the program by the full path it was installed to, so it works when ~/.local/bin is not on the desktop's PATH.
sed "s|^Exec=diacraft |Exec=\"$bin/diacraft\" |" "$here/$id.desktop" >"$entry"
chmod 644 "$entry" "$icon"

refresh_caches

echo "DiaCraft installed in $prefix"
case ":$PATH:" in
*":$bin:"*) ;;
*) echo "Add $bin to your PATH to run diacraft and diacraft-cli from a terminal." ;;
esac
