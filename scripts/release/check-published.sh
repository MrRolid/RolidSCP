#!/bin/bash
# The published release on GitHub, checked from outside (part of
# verify-release.sh, and run by CI after every release build):
#
#   scripts/release/check-published.sh VERSION WORKDIR
#
# - the release: not a draft, exactly the six files, its text the release
#   notes of the tag, or a later version of them committed after the tag (a
#   known problem found after the release, see docs/releases/README.md); the
#   tag annotated, the same here and on GitHub
# - every file downloaded to WORKDIR/dl; SHA256SUMS.asc checked with the
#   release key of the tag (docs/release-key.asc), whose fingerprint must be the
#   one in the release notes and both READMEs; every file in SHA256SUMS and
#   every line of it right
#
# Needs gh (logged in, or GH_TOKEN), gpg, python3, sha256sum and the tags.
set -uo pipefail
V=${1:?version}
W=${2:?work folder}
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
mkdir -p "$W"
fail() { echo "FAILED: $*"; exit 1; }
note() { echo; echo "== $(date '+%F %T') $*"; }

note "the release on GitHub"
EXPECTED=$(printf '%s\n' "rolidscp_${V}_amd64.deb" "rolidscp-${V}-1.x86_64.rpm" "RolidSCP-${V}-x86_64.AppImage" \
    "RolidSCP-${V}-x86_64.AppImage.zsync" SHA256SUMS SHA256SUMS.asc | sort)
gh release view "v$V" --json isDraft,isPrerelease,name,body,assets > "$W/release.json" || fail "no release v$V"
python3 - "$W/release.json" <<'EOF' || fail "release fields"
import json, sys
r = json.load(open(sys.argv[1]))
print(f"name: {r['name']}, draft: {r['isDraft']}, pre-release: {r['isPrerelease']}")
sys.exit(1 if r["isDraft"] else 0)
EOF
ASSETS=$(python3 -c 'import json,sys; [print(a["name"]) for a in json.load(open(sys.argv[1]))["assets"]]' "$W/release.json" | sort)
if [ "$ASSETS" != "$EXPECTED" ]; then
    echo "expected:"; echo "$EXPECTED"; echo "on GitHub:"; echo "$ASSETS"; fail "the files of the release"
fi
echo "files: $(echo "$ASSETS" | tr '\n' ' ')"
git show "v$V:docs/releases/$V.md" > "$W/notes.md" || fail "no docs/releases/$V.md in the tag"
# The tag's text first, then every later commit of the file on this branch.
n=0
for c in $(git rev-list --first-parent "v$V..HEAD" -- "docs/releases/$V.md"); do
    n=$((n + 1))
    git show "$c:docs/releases/$V.md" > "$W/notes-$n.md" 2>/dev/null && echo "$c" > "$W/notes-$n.commit"
done
WHICH=$(python3 - "$W/release.json" "$W" "$n" <<'EOF'
import json, os, sys
norm = lambda t: "\n".join(l.rstrip() for l in t.replace("\r\n", "\n").strip().split("\n"))
body = norm(json.load(open(sys.argv[1]))["body"])
w, n = sys.argv[2], int(sys.argv[3])
for name in ["notes.md"] + [f"notes-{i}.md" for i in range(1, n + 1)]:
    p = os.path.join(w, name)
    if os.path.exists(p) and norm(open(p, encoding="utf-8").read()) == body:
        print(name)
        sys.exit(0)
sys.exit(1)
EOF
) || fail "the text of the release is not docs/releases/$V.md of the tag or of a later commit"
if [ "$WHICH" = notes.md ]; then
    echo "the text is docs/releases/$V.md of the tag"
else
    echo "the text is docs/releases/$V.md of the later commit $(cat "$W/${WHICH%.md}.commit")"
fi

note "the tag"
[ "$(git cat-file -t "v$V")" = tag ] || fail "v$V is not an annotated tag"
LOCAL=$(git rev-parse "v$V^{commit}")
REMOTE=$(git ls-remote origin "refs/tags/v$V^{}" | cut -f1)
[ "$LOCAL" = "$REMOTE" ] || fail "v$V is $LOCAL here and $REMOTE on GitHub"
git cat-file -p "v$V" | sed -n '3,4p'
echo "commit $LOCAL, the same on GitHub"

note "download"
mkdir "$W/dl"
gh release download "v$V" -D "$W/dl" || fail "download"
(cd "$W/dl" && ls -l --time-style=+ | sed 1d | awk '{print $5, $NF}')

note "the signature of SHA256SUMS"
git show "v$V:docs/release-key.asc" > "$W/key.asc" || fail "no docs/release-key.asc in the tag"
export GNUPGHOME=$W/gnupg
mkdir -m 700 "$GNUPGHOME"
gpg --batch --quiet --import "$W/key.asc" || fail "the key does not import"
FPR=$(gpg --batch --with-colons --fingerprint | awk -F: '$1=="fpr"{print $10; exit}')
echo "release key: $FPR"
for doc in "docs/releases/$V.md" README.md docs/README.cs.md; do
    SHOWN=$(git show "v$V:$doc" | tr '\n' ' ' | grep -oE '([0-9A-F]{4} +){9}[0-9A-F]{4}' | head -1 | tr -dc '0-9A-F')
    [ "$SHOWN" = "$FPR" ] || fail "the fingerprint in $doc ($SHOWN) is not the key's"
    echo "the fingerprint in $doc is the key's"
done
gpg --batch --status-fd 3 --verify "$W/dl/SHA256SUMS.asc" "$W/dl/SHA256SUMS" 3> "$W/status" || fail "bad signature"
grep -q "^\[GNUPG:\] VALIDSIG $FPR " "$W/status" || fail "not signed by the release key"
echo "good signature by $FPR"
gpgconf --kill all 2>/dev/null || true

note "the checksums"
(cd "$W/dl" && sha256sum -c --strict SHA256SUMS) || fail "a checksum"
LISTED=$(awk '{print $2}' "$W/dl/SHA256SUMS" | sed 's/^\*//' | sort)
WANT=$(echo "$EXPECTED" | grep -vx -e SHA256SUMS -e SHA256SUMS.asc)
[ "$LISTED" = "$WANT" ] || fail "SHA256SUMS does not list exactly the files of the release"
echo "every file listed once and right"

echo; echo "the published release $V is right"
