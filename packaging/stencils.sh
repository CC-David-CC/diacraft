# shellcheck shell=bash disable=SC2034 # the variables this file sets are read by the scripts that source it
# What the packages share about the stencil files (of the stencils-on-demand design): a stencil outside the basic set is one pre-built
# `.diacraft-stencil` file that a program reads from the disk when a master of it is first needed, and a package that holds none gives a program that cannot draw them. The
# package scripts (package.sh, the .deb, .rpm, AppImage and .msi scripts, mcp-bundle.sh) put the files in, and the scripts that look at a package (smoke.sh, check-rpm.sh,
# check-msi.sh, mcp-bundle-check.sh) look at them. Each reads this file with `source`; it is not run on its own, and it changes no shell option. The script that reads it defines
# `die` first (common.sh does, and so do the scripts that do not read common.sh). It uses bash 3.2 syntax, because the bash of macOS is that.
#
# **Where the files come from.** `cargo xtask stencils` writes them into `stencils/` of each folder under `target/` that holds a built `diacraft` (so `target/release/stencils`
# and `target/<triple>/release/stencils`), which is the BIN_DIR a package script is given: the files are beside the programs, as a development build reads them.
#
# **What is checked.** The index of the stencils (`crates/engine/stencil-index/*.tsv`, written by the same command and committed) names each file of the build with its size and its SHA-256, so
# a folder is the build's own only when it holds exactly those files: not one missing, not one of another build (a name holds the first 16 digits of the digest, so an older
# file is another name), and no byte changed. A program reads a file by the same two numbers, and answers with words when they differ, so a package with a wrong file
# would only fail when a person opens a stencil: the scripts stop it first. `DIACRAFT_STENCIL_INDEX` names another folder of index files, which the tests of the scripts use.

stencil_suffix=.diacraft-stencil
# What is said after a folder that holds the wrong files.
stencil_hint="run \`cargo xtask stencils\` after the build: it puts the files beside the built programs"

# The folder this file is in, made whole when the file is read: the scripts are started by a relative path (`bash packaging/smoke.sh`), and some leave the folder they were started in before they
# look at a stencil file.
stencils_here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

# The folder of the index: the repository's, or the one DIACRAFT_STENCIL_INDEX names.
stencil_index_dir() {
    if [ -n "${DIACRAFT_STENCIL_INDEX:-}" ]; then
        printf '%s\n' "$DIACRAFT_STENCIL_INDEX"
    else
        printf '%s\n' "${stencils_here%/*}/crates/engine/stencil-index"
    fi
}

# The files the index names, one to a line, sorted: NAME TAB SIZE TAB SHA-256. A line that is not of that form stops the script (an index of another kind is no index).
stencil_index_files() {
    local dir lines
    dir=$(stencil_index_dir) || exit 1
    [ -d "$dir" ] || die "there is no stencil index: $dir is not a folder"
    lines=$(cat "$dir"/*.tsv | awk -F'\t' '$1 == "file" { print $2 "\t" $3 "\t" $4 }' | LC_ALL=C sort) || exit 1
    [ -n "$lines" ] || die "the stencil index in $dir names no file"
    printf '%s\n' "$lines" | awk -F'\t' -v suffix="$stencil_suffix" '
        NF != 3 || $1 !~ /^[a-z0-9._-]+$/ || $2 !~ /^[0-9]+$/ || $3 !~ /^[0-9a-f]+$/ || length($3) != 64 || substr($1, length($1) - length(suffix) + 1) != suffix { bad = $0 }
        END { if (bad != "") { print bad; exit 1 } }' >/dev/null || die "the stencil index in $dir holds a line that is no file's name, size and SHA-256"
    printf '%s\n' "$lines"
}

# The files of a folder, as the index says them (NAME TAB SIZE TAB SHA-256, sorted): the `.diacraft-stencil` files of it and no others. None for a folder with none.
stencil_folder_files() { # stencil_folder_files DIR
    local sums
    if command -v sha256sum >/dev/null 2>&1; then
        sums=sha256sum
    elif command -v shasum >/dev/null 2>&1; then
        sums="shasum -a 256"
    else
        die "neither sha256sum nor shasum is here: the stencil files cannot be looked at"
    fi
    (
        cd "$1" || exit 1
        set -- *"$stencil_suffix"
        # A pattern that matches nothing stays as it is: no file here.
        [ -e "$1" ] || exit 0
        {
            wc -c -- "$@" | awk '$2 != "total" { print "S\t" $2 "\t" $1 }'
            # shellcheck disable=SC2086 # $sums is a command and its option
            $sums -- "$@" | awk '{ name = $2; sub(/^\*/, "", name); print "H\t" name "\t" $1 }'
        } | awk -F'\t' '$1 == "S" { size[$2] = $3 } $1 == "H" { digest[$2] = $3 } END { for (name in size) print name "\t" size[name] "\t" digest[name] }' | LC_ALL=C sort
    )
}

# Stops, saying what is wrong, unless the folder DIR holds exactly the stencil files of the index. WHAT is what the folder is, in the words of the message.
check_stencils() { # check_stencils DIR WHAT
    local dir=$1 what=$2 wanted found
    [ -d "$dir" ] || die "$what has no stencil files: there is no folder $dir ($stencil_hint)"
    wanted=$(stencil_index_files) || exit 1
    found=$(stencil_folder_files "$dir") || exit 1
    [ -n "$found" ] || die "$what has no stencil file: $dir holds none ($stencil_hint)"
    [ "$wanted" != "$found" ] || return 0
    local said
    said=$(
        awk -F'\t' '
            FNR == NR { want[$1] = $2 "\t" $3; next }
            { have[$1] = $2 "\t" $3 }
            function add(text) { said = said (said == "" ? "" : "; ") text }
            END {
                for (name in want) {
                    if (!(name in have)) { missing = missing " " name; nm++ }
                    else if (have[name] != want[name]) { changed = changed " " name; nc++ }
                }
                for (name in have) { if (!(name in want)) { extra = extra " " name; ne++ } }
                if (nm) { add(nm " missing:" substr(missing, 1, 300)) }
                if (nc) { add(nc " with another size or SHA-256 than the index says:" substr(changed, 1, 300)) }
                if (ne) { add(ne " that the index does not name:" substr(extra, 1, 300)) }
                print said
            }' <(printf '%s\n' "$wanted") <(printf '%s\n' "$found")
    )
    die "$what holds stencil files that are not the build's: $said ($stencil_hint; the index names $(printf '%s\n' "$wanted" | wc -l | tr -d ' ') files, $dir holds $(printf '%s\n' "$found" | wc -l | tr -d ' '))"
}

# Puts the stencil files of the folder SRC (the one beside the built programs) into the folder DEST of a package, which is made when it is not there, and checks them in both places.
add_stencils() { # add_stencils SRC DEST
    check_stencils "$1" "the folder of the programs"
    mkdir -p "$2"
    chmod 755 "$2"
    cp "$1"/*"$stencil_suffix" "$2/"
    chmod 644 "$2"/*"$stencil_suffix"
    check_stencils "$2" "the package"
}

# Looks at a command line the way a person's program is used: a master of a stencil outside the basic set is dropped, and a stencil that comes in a file is
# opened, with no folder named, so that the program finds the files by its own place. Then the same program is copied to a folder that has no stencil files, and it must refuse the same
# drop in the words of `stencil_unavailable`: a program that dropped it holds the tables of the stencils, which the release leaves out, and the files would prove nothing.
# PREFIX, when it is given, is a command put before the program (`arch -x86_64`), split into words as the RUN_WITH of mcp-bundle-check.sh is. Nothing is left in WORKDIR.
check_cli_stencils() { # check_cli_stencils CLI WORKDIR [PREFIX]
    local cli=$1 lone=$2/lone-cli prefix=${3:-} said
    mkdir -p "$lone"
    # `DIACRAFT_STENCILS_DIR` names a folder before any other (docs/development.md): a person's own setting is not what this looks at.
    # shellcheck disable=SC2086 # the prefix is a command and its options, split into words
    said=$(env -u DIACRAFT_STENCILS_DIR $prefix "$cli" run --cmd file.new --cmd shape.drop --params '{"master":"arrows.simple","stencil":"arrows","page":1,"x":2,"y":3}' \
        --cmd stencil.open --params '{"id":"crops-flowers"}' 2>&1 </dev/null) || die "the command line did not drop a master of Arrow Shapes and open Flowers from the stencil files (where a build has none beside the programs, $stencil_hint): $(printf '%s' "$said" | tail -c 400)"
    # The command line prints one line of JSON for each command it ran: `{"command":"shape.drop","result":{...}}`, then the same for `stencil.open`.
    case $said in
    *'"command":"shape.drop","result":'*'"command":"stencil.open","result":'*) ;;
    *) die "the command line answered no drop of a master of Arrow Shapes and no opening of Flowers: $(printf '%s' "$said" | tail -c 400)" ;;
    esac
    cp "$cli" "$lone/$(basename "$cli")"
    # shellcheck disable=SC2086
    if said=$(env -u DIACRAFT_STENCILS_DIR $prefix "$lone/$(basename "$cli")" run --cmd file.new --cmd shape.drop --params '{"master":"arrows.simple","stencil":"arrows","page":1,"x":2,"y":3}' 2>&1 </dev/null); then
        die "the command line dropped a master of Arrow Shapes where no stencil file is: it holds the tables of the stencils, which a release leaves out"
    fi
    case $said in
    *stencil_unavailable*) ;;
    *) die "the command line, where no stencil file is, did not answer with stencil_unavailable: $(printf '%s' "$said" | tail -c 400)" ;;
    esac
    rm -rf "$lone"
}
