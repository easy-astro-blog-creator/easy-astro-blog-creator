#!/bin/sh
# Installs `dx`, the Dioxus command line tool. Used by the dev container and by GitHub Actions.
set -eu

version=0.7.12
machine=$(uname -m)
case "$machine" in
    x86_64) sha256=3b69ca89fee16282f3486a87e5f0fa6e2eb3e44f4fc72f0ac38dae5b86a20dcb ;;
    aarch64) sha256=4e624bfa5aa01814b184d84c940fa9853f53fb09f858a16375b47de2c80c5037 ;;
    *)
        echo "There is no ready-made dx for $machine, use: cargo install dioxus-cli@$version" >&2
        exit 1
        ;;
esac

archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
curl --fail --silent --show-error --location --retry 3 --output "$archive" \
    "https://github.com/DioxusLabs/dioxus/releases/download/v$version/dx-$machine-unknown-linux-gnu.tar.gz"
echo "$sha256  $archive" | sha256sum --check --quiet
tar --extract --gzip --file "$archive" --directory "${CARGO_HOME:-$HOME/.cargo}/bin" dx
