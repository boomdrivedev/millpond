#!/bin/sh
# Every file of the tree that carries millpond's version gives 0.0.0, the
# workspace's, which the crate takes: the files `set-version.sh --files`
# lists, Cargo.lock's entry for millpond among them. main names no
# release, and a release's tag names a release commit in which
# set-version.sh wrote the release's (main-names-version-0-0-0;
# a-release-tags-a-release-commit-off-main;
# a-build-takes-its-version-from-its-tree).
#
# And set-version.sh, which the release job runs on the landing it
# releases, run on a scratch copy of those files with a version no release
# has, leaves each giving that version and changes no line but the ones
# that give it; refuses a version that is not major.minor.patch, and a
# file with no version, naming it, and writes nothing then.
#
# boom's check-versions.sh at boomdrivedev/boom c2e8baa3, sluice's at
# b6c30e78, for millpond: the marketplace's and the plugin manifests'
# checks are dropped, since millpond has no plugin, its refusal of a file
# with no version is of Cargo.toml's, and its scratch folder is named
# millpond-versions.
set -u
root=$(cd "$(dirname "$0")" && pwd)
cd "$root" || exit 1

files=$(sh set-version.sh --files) || {
  echo "versions: set-version.sh --files failed" >&2
  exit 1
}

# The workspace's version in the tree at $1.
workspace() {
  awk '
    /^\[/ { section = $0 }
    section == "[workspace.package]" && /^version = "/ {
      gsub(/^version = "|"$/, "")
      print
      exit
    }
  ' "$1/Cargo.toml"
}

# Each place the tree at $1 gives millpond's version, a line of where and
# the version it gives, "none" where it gives none, for each of the files.
carried() {
  for file in $files; do
    case $file in
    Cargo.toml)
      version=$(workspace "$1")
      printf '%s\t%s\n' "$file" "${version:-none}"
      ;;
    Cargo.lock)
      awk '
          function flush() {
            if (package && !sourced) print "Cargo.lock: " name "\t" (version == "" ? "none" : version)
            package = 0
            sourced = 0
            name = ""
            version = ""
          }
          /^\[\[package\]\]$/ { flush(); package = 1; next }
          package && /^name = "/ { name = $0; gsub(/^name = "|"$/, "", name) }
          package && /^version = "/ { version = $0; gsub(/^version = "|"$/, "", version) }
          package && /^source = / { sourced = 1 }
          END { flush() }
        ' "$1/$file"
      ;;
    *)
      printf '%s\t%s\n' "$file" "unread: check-versions.sh has no reader for it"
      ;;
    esac
  done
}

# Each place in the tree at $1 that does not give the version $2, said with
# $3 ahead of it; fails where there is one.
agree() {
  carried "$1" | awk -F '\t' -v want="$2" -v said="$3" '
    $2 != want {
      print said $1 " gives " $2 ", and the workspace " want > "/dev/stderr"
      failed = 1
    }
    END { exit failed }
  '
}

status=0
version=$(workspace .)
if [ -z "$version" ]; then
  echo "versions: Cargo.toml gives no version under [workspace.package]" >&2
  exit 1
fi
# main's tree names no release: a release's version is written only into
# the release commit its tag names.
main=0.0.0
if [ "$version" != "$main" ]; then
  echo "versions: Cargo.toml gives $version under [workspace.package]; main's tree gives $main" >&2
  status=1
fi
agree . "$version" "versions: " || status=1

# The release's writer on a scratch copy.
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/millpond-versions.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
copy() {
  rm -rf "$scratch/tree"
  for file in $files; do
    mkdir -p "$scratch/tree/$(dirname "$file")"
    cp "$file" "$scratch/tree/$file"
  done
}
# Whether the copy still holds the tree's files as they are; says which
# differs, after $1.
unchanged() {
  for file in $files; do
    cmp -s "$file" "$scratch/tree/$file" || {
      echo "versions: $1 changed $file" >&2
      return 1
    }
  done
}

copy
release=98.76.54
if ! sh set-version.sh "$release" "$scratch/tree"; then
  echo "versions: set-version.sh $release failed" >&2
  exit 1
fi
agree "$scratch/tree" "$release" "versions: set-version.sh $release left " || status=1
for file in $files; do
  # A line it changed gives the version; it changes as many as it writes.
  changes=$(diff "$file" "$scratch/tree/$file")
  removed=$(printf '%s\n' "$changes" | grep -c '^<')
  added=$(printf '%s\n' "$changes" | grep -c '^>')
  stray=$(printf '%s\n' "$changes" | grep '^>' | grep -vF "\"$release\"")
  if [ "$removed" != "$added" ] || [ -n "$stray" ]; then
    echo "versions: set-version.sh $release changed $file beyond its versions:" >&2
    printf '%s\n' "$changes" >&2
    status=1
  fi
done

# A version that is not major.minor.patch is refused, and nothing written.
copy
if sh set-version.sh 0.98 "$scratch/tree" 2>"$scratch/said"; then
  echo "versions: set-version.sh 0.98 did not refuse the version" >&2
  status=1
elif ! grep -Fq '0.98 is not a version major.minor.patch' "$scratch/said"; then
  echo "versions: set-version.sh 0.98 refused without saying 0.98 is not a version:" >&2
  cat "$scratch/said" >&2
  status=1
fi
unchanged "set-version.sh 0.98" || status=1

# A file with no version is refused, naming it, and nothing written.
copy
manifest=Cargo.toml
grep -v '^version = "' "$manifest" >"$scratch/tree/$manifest"
cp "$scratch/tree/$manifest" "$scratch/stripped"
if sh set-version.sh "$release" "$scratch/tree" 2>"$scratch/said"; then
  echo "versions: set-version.sh $release did not refuse $manifest with no version" >&2
  status=1
elif ! grep -Fq "$manifest" "$scratch/said"; then
  echo "versions: set-version.sh $release refused $manifest with no version without naming it:" >&2
  cat "$scratch/said" >&2
  status=1
fi
for file in $files; do
  [ "$file" = "$manifest" ] && want=$scratch/stripped || want=$file
  cmp -s "$want" "$scratch/tree/$file" || {
    echo "versions: set-version.sh $release changed $file though it refused $manifest" >&2
    status=1
  }
done
left=$(find "$scratch/tree" -name '*.set-version')
if [ -n "$left" ]; then
  echo "versions: set-version.sh $release left its scratch files behind: $left" >&2
  status=1
fi

[ "$status" -ne 0 ] || echo "versions: every file gives $version, and set-version.sh writes each"
exit $status
