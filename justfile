# A bare `just` lists the recipes.
[private]
default:
    @just --list

# Outside the dev shell the recipe runs itself inside `nix develop`, which
# has cargo and puts the window libraries on LD_LIBRARY_PATH.

# Run the library viewer
app:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! command -v cargo >/dev/null; then
        exec nix develop --command just app
    fi
    cargo run -p epubsync-app

# Run the command from the working tree, e.g. `just cli list`
cli *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! command -v cargo >/dev/null; then
        exec nix develop --command just cli {{args}}
    fi
    cargo run -q -p epubsync-cli -- {{args}}

# The tap checkout is expected next to this repo. Override with
#     just TAP=~/src/homebrew-tap release 0.1.2

TAP := "../homebrew-tap"

# Cut a release: bump the version, tag, push, and update the Homebrew tap
release version:
    #!/usr/bin/env bash
    set -euo pipefail
    version="{{version}}"
    tap="{{TAP}}"

    # cargo comes from the Nix dev shell. Outside it, run the recipe inside.
    if ! command -v cargo >/dev/null; then
        exec nix develop --command just TAP="$tap" release "$version"
    fi

    [ "$(git branch --show-current)" = main ] || { echo "not on main"; exit 1; }
    [ -z "$(git status --porcelain)" ] || { echo "the tree is not clean"; exit 1; }
    [ -d "$tap/.git" ] || { echo "no tap checkout at $tap"; exit 1; }
    git fetch -q origin
    [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || { echo "main is not pushed"; exit 1; }

    # 1. Bump the version in the workspace, the flake, and the lock file.
    sed -i "s/^version = \".*\"$/version = \"$version\"/" Cargo.toml
    sed -i "s/version = \".*\";/version = \"$version\";/" flake.nix
    cargo build -q -p epubsync-cli
    git add Cargo.toml Cargo.lock flake.nix
    git commit -q -m "Release $version"

    # 2. Tag and push.
    git tag -a "v$version" -m "EpubSync $version"
    git push -q origin main "v$version"
    echo "pushed v$version"

    # 3. Wait for the release workflow to publish the signed app and the
    #    cask. The build and the notarization take several minutes.
    echo "waiting for the release workflow: https://github.com/ahacop/epubsync/actions"
    cask=$(mktemp)
    for _ in $(seq 1 90); do
        gh release download "v$version" --repo ahacop/epubsync --pattern epubsync.rb --output "$cask" --clobber 2>/dev/null && [ -s "$cask" ] && break
        sleep 20
    done
    [ -s "$cask" ] || { echo "no epubsync.rb on release v$version"; exit 1; }

    # 4. Copy the cask into the tap, delete the old formula, and push the tap.
    git -C "$tap" pull -q --ff-only
    mkdir -p "$tap/Casks"
    mv "$cask" "$tap/Casks/epubsync.rb"
    git -C "$tap" add Casks/epubsync.rb
    if [ -e "$tap/Formula/epubsync.rb" ]; then
        git -C "$tap" rm -q Formula/epubsync.rb
    fi
    git -C "$tap" commit -q -m "epubsync $version"
    git -C "$tap" push -q
    echo "tap updated to $version"

[doc("Build EpubSync.app on macOS, ad-hoc signed and without Sparkle, and open it")]
bundle:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! command -v cargo >/dev/null; then
        exec nix develop --command just bundle
    fi
    cargo build --release -p epubsync-cli -p epubsync-app
    macos/bundle.sh
    open target/macos/EpubSync.app
