#!/usr/bin/env bash
# Installs File-drop for this user only: the two programs, the entry in the start menu, and the start at sign-in.
# Nothing outside the home folder is touched, and no password is needed. It is also how to update.
#
#   bash linux/install.sh            build it if needed, and install it
#   bash linux/install.sh --remove   take it away again. Received files stay
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
id=io.github.lutralutraq77.FileDrop
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
units="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"

systemd() { command -v systemctl >/dev/null && systemctl --user show-environment >/dev/null 2>&1; }

case "${1:-}" in
--remove)
  if systemd; then systemctl --user disable --now file-drop.service 2>/dev/null || true; fi
  rm -f "$bin/file-drop-window" "$bin/file-drop-background" "$units/file-drop.service" \
    "$data/applications/$id.desktop" "$data/icons/hicolor/scalable/apps/$id.svg"
  if systemd; then systemctl --user daemon-reload; fi
  echo "File-drop is removed. If it was still running, it ends when you sign out."
  exit
  ;;
"") ;;
*)
  echo "Usage: bash linux/install.sh [--remove]" >&2
  exit 2
  ;;
esac

# The programs lie next to this script in a download. In the source code they are built.
from="$here"
if [ ! -e "$from/file-drop-window" ]; then
  from="${FILE_DROP_BUILT:-}"
  if [ -z "$from" ]; then
    (cd "$here/.." && cargo build --release -p background -p file-drop-window)
    from="$here/../target/release"
  fi
fi

fill() { # fill <file> <to>: with the real folder in the place of @BIN@
  local text
  text="$(cat "$1")"
  printf '%s\n' "${text//@BIN@/"$bin"}" >"$2"
}
mkdir -p "$bin" "$units" "$data/applications" "$data/icons/hicolor/scalable/apps"
install -m 755 "$from/file-drop-window" "$from/file-drop-background" "$bin/"
install -m 644 "$here/$id.svg" "$data/icons/hicolor/scalable/apps/"
fill "$here/$id.desktop" "$data/applications/$id.desktop"
fill "$here/file-drop.service" "$units/file-drop.service"

echo "File-drop is installed. Open it from your launcher, or with: $bin/file-drop-window"
if systemd; then
  systemctl --user daemon-reload
  systemctl --user enable file-drop.service
  systemctl --user restart file-drop.service
  echo "Its background part runs now, and starts by itself when you sign in."
else
  echo "This computer has no systemd for users, so the background part starts with the window."
  echo "In Sway, add this line to ~/.config/sway/config to start it at sign-in: exec $bin/file-drop-background"
fi
