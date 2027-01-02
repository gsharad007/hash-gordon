#!/usr/bin/env bash
# usage: install.sh [--no-start] [--no-extension] [--uninstall] (installs the programs beside this script for your user only)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib="${XDG_DATA_HOME:-$HOME/.local/share}/hash-gordon/app"
links="$HOME/.local/bin"
entry="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/hash-gordon.desktop"
menu="${XDG_DATA_HOME:-$HOME/.local/share}/applications/hash-gordon.desktop"
programs=(hash-gordon hash-gordon-host hash-gordon-watch hash-gordon-tray)
start=yes extension=yes uninstall=no
for wanted in "$@"; do
  case $wanted in
    --no-start) start=no ;;
    --no-extension) extension=no ;;
    --uninstall) uninstall=yes ;;
    *) echo "usage: install.sh [--no-start] [--no-extension] [--uninstall]"; exit 2 ;;
  esac
done
launcher() {
  mkdir -p "$(dirname "$1")"
  printf '[Desktop Entry]\nType=Application\nName=Hash Gordon\nIcon=hash-gordon\nExec="%s"\nTerminal=false\n' "$lib/hash-gordon-tray" > "$1"
}

# WHY: removing a program does not end the copy of it that is running
stop_running() {
  local exe pid real
  real=$(readlink -f "$lib")
  for exe in /proc/[0-9]*/exe; do
    pid=${exe#/proc/}
    case $(readlink "$exe" 2> /dev/null) in
      # WHY: status 1 is a process that ended of its own accord since it was found
      "$real"/hash-gordon*) kill "${pid%/exe}" 2> /dev/null || [ $? -eq 1 ] ;;
    esac
  done
}

if [ "$uninstall" = yes ]; then
  stop_running
  if [ -x "$lib/hash-gordon" ]; then
    "$lib/hash-gordon" browser remove
    "$lib/hash-gordon" icons remove
    "$lib/hash-gordon" menu remove
  fi
  for program in "${programs[@]}"; do rm -f "$links/$program" "$lib/$program"; done
  rm -f "$entry" "$menu" "$lib/hash-gordon.xpi"
  echo "Hash Gordon is removed; its history is kept"
  exit
fi
mkdir -p "$lib" "$links"
for program in "${programs[@]}"; do
  install -m 755 "$here/$program" "$lib/$program"
  ln -sf "$lib/$program" "$links/$program"
done
"$lib/hash-gordon" browser install
"$lib/hash-gordon" icons install
"$lib/hash-gordon" menu install
for sandboxed in "$HOME/snap/firefox" "$HOME/.var/app/org.mozilla.firefox" "$HOME/.var/app/io.gitlab.librewolf-community"; do
  [ ! -d "$sandboxed" ] || echo "note: the browser kept under $sandboxed is a Snap or Flatpak, which cannot start the helper"
done
# WHY: a desktop entry gives these characters a meaning, so such a folder cannot be written in one
unsafe='["\\$`%[:cntrl:]]'
if [[ $lib =~ $unsafe ]]; then
  echo "it is not in the menu and does not start at login: the folder $lib holds a character such an entry cannot"
else
  launcher "$menu"
  if [ "$start" = yes ]; then
    launcher "$entry"
    # WHY: with no desktop in reach there is no taskbar to start it in
    if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
      nohup "$lib/hash-gordon-tray" > /dev/null 2>&1 &
      echo "it is running in the taskbar and starts there at each login, from: $links/hash-gordon-tray"
    else
      echo "it starts in the taskbar at your next login; start it now from your applications menu, or with: $links/hash-gordon-tray"
    fi
  fi
fi
if [ "$extension" = yes ] && [ -f "$here/hash-gordon.xpi" ]; then
  install -m 644 "$here/hash-gordon.xpi" "$lib/hash-gordon.xpi"
  browser=
  for name in firefox librewolf; do
    if command -v "$name" > /dev/null; then browser=$name; fi
  done
  if [ -n "$browser" ]; then
    "$browser" "$lib/hash-gordon.xpi" > /dev/null 2>&1 &
  else
    echo "no LibreWolf or Firefox found: open $lib/hash-gordon.xpi in it later"
  fi
fi
