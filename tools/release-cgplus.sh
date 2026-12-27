#!/bin/bash
# Publishes a CG100+ version for the app to offer, without a new app: tools/release.sh cgplus runs this.
#   tools/release.sh cgplus BUILD ["what's new" 2 to 4 lines, one argument each]             checks, publishes nothing
#   tools/release.sh cgplus --publish BUILD ["what's new" ...]                               the release
# BUILD: a cg100-addins build folder with parts.json, CGOS.g3a and the CG*.CGP (and mpm.bin only if the loader changed;
# packaging/cgplus/os.json: which calculators need the OS written too). What goes where:
#   1. Cloudflare Pages: the files as /dl/cgplus-VERSION-NAME, added to /dl/VERSIONS so later deploys keep them.
#   2. Every file is downloaded again and its SHA-256 compared.
#   3. GitHub release vVERSION of $REPO: only cgplus.json, marked latest. The app reads
#      releases/latest/download/cgplus.json, so EVERY later release there has to carry a cgplus.json too.
# The list goes last: until it is out, nobody is offered a file that isn't there yet.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=PointOfPressure/cg100-plus
PROJECT=casio-unlocked
SITE_URL=https://$PROJECT.pages.dev
say() { echo "== $*"; }
die() { echo "release-cgplus.sh: $*" >&2; exit 1; }
PUBLISH=
[ "${1:-}" = --publish ] && { PUBLISH=1; shift; }
BUILD=${1:?usage: tools/release.sh cgplus [--publish] BUILD NEWS NEWS [NEWS [NEWS]]}; shift
[ -f "$BUILD/parts.json" ] || die "$BUILD has no parts.json"
BIN=${CU_BIN:-target/linux-z/release/casio-unlocked}
[ -x "$BIN" ] || die "no app at $BIN to check the list with (tools/make-dist.sh, or CU_BIN=...)"
OUT=$(mktemp -d); trap 'rm -rf "$OUT"' EXIT

# The files under their public names, and the list. The tool refuses a file that isn't parts.json's.
V=$(tools/cgplus-list.py release "$BUILD" "$OUT" "$SITE_URL/dl" "$(date -u +%Y-%m-%d)" "$@")
"$BIN" cgplus "$OUT/cgplus.json" || die "the app refuses the list"
say "CG100+ $V: $(du -cb "$OUT"/cgplus-"$V"-* | tail -1 | cut -f1) bytes in $(ls "$OUT"/cgplus-"$V"-* | wc -l) files"
if [ -z "$PUBLISH" ]; then
    cat "$OUT/cgplus.json"
    say "checked, nothing published. For the release: tools/release.sh cgplus --publish ..."
    exit 0
fi

[ -z "$(git status --porcelain)" ] || die "the tree has uncommitted changes; commit first"
[ -f site/latest.json ] && [ -f site/index.html ] || die "site/ isn't the live site here: a deploy from this folder would take the app's downloads away"
gh release view "v$V" --repo "$REPO" >/dev/null 2>&1 && die "CG100+ v$V is already released"
gh api "repos/$REPO/git/ref/tags/v$V" >/dev/null 2>&1 || die "$REPO has no tag v$V: push the source of this version first (GPL)"
live=$(curl -fsSL --max-time 20 "https://github.com/$REPO/releases/latest/download/cgplus.json" 2>/dev/null \
    | python3 -Ic 'import json,sys; print(json.load(sys.stdin)["version"])' 2>/dev/null || true)
[ -z "$live" ] || { [ "$live" != "$V" ] && [ "$(printf '%s\n%s\n' "$live" "$V" | sort -V | tail -1)" = "$V" ]; } || die "the live CG100+ is $live, this is $V"

# 1. Pages. It replaces the whole site, so whatever is live and missing here is fetched back first.
curl -fsSL --max-time 20 "$SITE_URL/dl/VERSIONS" -o "$OUT/VERSIONS.live" || die "can't read the live /dl/VERSIONS"
curl -fsSL --max-time 20 "$SITE_URL/latest.json" | cmp -s - site/latest.json || die "site/latest.json isn't the live one: this deploy would put an old app back"
while read -r f; do
    [[ $f =~ ^[A-Za-z0-9._-]+$ ]] || continue
    [ -f site/dl/RETIRED ] && grep -qxF "$f" site/dl/RETIRED && continue
    [ -f "site/dl/$f" ] || { say "fetching back $f from the live site"; curl -fsSL "$SITE_URL/dl/$f" -o "site/dl/$f"; }
done < "$OUT/VERSIONS.live"
cp "$OUT"/cgplus-"$V"-* site/dl/
{ cat site/dl/VERSIONS "$OUT/VERSIONS.live"; (cd "$OUT" && ls cgplus-"$V"-*); } | awk '!s[$0]++' > site/dl/VERSIONS.new
mv site/dl/VERSIONS.new site/dl/VERSIONS
say "deploying site/ to Pages"
log=$(wrangler pages deploy site --project-name "$PROJECT" --branch main --commit-dirty=true --commit-message "CG100+ $V" 2>&1) \
    || { echo "$log" | tail -20 >&2; die "wrangler pages deploy failed"; }

# 2. What people will get.
for f in "$OUT"/cgplus-"$V"-*; do
    n=${f##*/}; want=$(sha256sum "$f" | cut -c1-64); have=
    for _ in 1 2 3 4 5 6; do
        have=$(curl -fsSL --max-time 120 "$SITE_URL/dl/$n" | sha256sum | cut -c1-64 || true)
        [ "$have" = "$want" ] && break
        sleep 10
    done
    [ "$have" = "$want" ] || die "$SITE_URL/dl/$n serves $have, expected $want. The list is not out, so no one is offered it"
    say "ok $SITE_URL/dl/$n"
done

# 3. The list.
gh release create "v$V" "$OUT/cgplus.json" --repo "$REPO" --verify-tag --latest --title "CG100+ $V" --notes "$(printf -- '- %s\n' "$@")

Get it with Casio Unlocked: $SITE_URL/"
for _ in 1 2 3 4 5 6; do
    curl -fsSL --max-time 20 "https://github.com/$REPO/releases/latest/download/cgplus.json" | cmp -s - "$OUT/cgplus.json" && break
    sleep 10
done
curl -fsSL --max-time 20 "https://github.com/$REPO/releases/latest/download/cgplus.json" | cmp -s - "$OUT/cgplus.json" || die "the list isn't the live one yet"
tools/cgplus-list.py remember "$BUILD"
say "CG100+ $V is out. Commit packaging/cgplus/known.json."
