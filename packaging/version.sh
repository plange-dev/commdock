#!/bin/sh
# Versionsregel: nightly ist immer genau eine Version hoeher als main.
# Nach x.y.9 folgt x.(y+1).0.
#   version.sh show          aktuelle Version
#   version.sh next 1.0.9    naechste Version ausgeben
#   version.sh bump          nightly auf die Version nach origin/main setzen
#   version.sh check         pruefen, ob diese Version genau eins ueber origin/main liegt
set -e
cd "$(dirname "$0")/.."
read_version() { sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"$/\1/p' | head -1; }
next() { echo "$1" | awk -F. 'NF != 3 { exit 1 } { if ($3 >= 9) print $1 "." $2 + 1 ".0"; else print $1 "." $2 "." $3 + 1 }'; }
have=$(read_version < Cargo.toml)
case "$1" in
  show) echo "$have" ;;
  next) next "$2" ;;
  bump|check)
    git fetch -q origin +refs/heads/main:refs/remotes/origin/main
    main=$(git show origin/main:Cargo.toml | read_version)
    want=$(next "$main")
    if [ "$1" = check ]; then
      echo "main $main, nightly $have, erwartet $want"
      [ "$have" = "$want" ]
    else
      sed -i "0,/^version = \".*\"/s//version = \"$want\"/" Cargo.toml
      cargo update --workspace --offline 2>/dev/null || cargo update --workspace
      echo "$have -> $want"
    fi ;;
  *) sed -n '2,8p' "$0"; exit 1 ;;
esac
