#!/usr/bin/env sh
# Installs the latest radio-graden release binary into ~/.local/bin.
set -eu

OWNER="fireinrain"
REPO="radio-garden"
BIN="radio-graden"

os_name="$(uname -s)"
case "$os_name" in
    Darwin) os_slug="macos" ;;
    Linux) os_slug="linux" ;;
    *)
        echo "Unsupported operating system: $os_name" >&2
        exit 1
        ;;
esac

arch_name="$(uname -m)"
case "$arch_name" in
    x86_64 | amd64) arch_slug="x86_64" ;;
    arm64 | aarch64)
        if [ "$os_slug" = "macos" ]; then
            arch_slug="aarch64"
        else
            echo "No prebuilt binary for Linux/$arch_name. Install from source:" >&2
            echo "  cargo install radio-graden" >&2
            exit 1
        fi
        ;;
    *)
        echo "Unsupported architecture: $arch_name" >&2
        exit 1
        ;;
esac

slug="${os_slug}-${arch_slug}"
archive="${BIN}-${slug}.tar.gz"
url="https://github.com/${OWNER}/${REPO}/releases/latest/download/${archive}"

dest="${HOME}/.local/bin"
mkdir -p "$dest"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading $url ..."
curl -fL --retry 3 -o "$tmp/$archive" "$url"

tar -xzf "$tmp/$archive" -C "$tmp"
cp "$tmp/$BIN" "$dest/$BIN"
chmod 0755 "$dest/$BIN"

echo "Installed $BIN to $dest/$BIN"
case ":$PATH:" in
    *":$dest:"*) ;;
    *)
        echo ""
        echo "NOTE: $dest is not on your PATH. Add it with:"
        echo '  export PATH="$HOME/.local/bin:$PATH"'
        ;;
esac