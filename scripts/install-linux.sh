#!/usr/bin/env bash
# usage: install.sh [--no-start] [--no-extension] [--uninstall] (installs the programs beside this script for your user only)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib="${XDG_DATA_HOME:-$HOME/.local/share}/hash-gordon/app"
links="$HOME/.local/bin"
entry="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/hash-gordon.desktop"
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
if [ "$uninstall" = yes ]; then
  if [ -x "$lib/hash-gordon" ]; then
    "$lib/hash-gordon" browser remove
    "$lib/hash-gordon" icons remove
  fi
  for program in "${programs[@]}"; do rm -f "$links/$program" "$lib/$program"; done
  rm -f "$entry" "$lib/hash-gordon.xpi"
  echo "Hash Gordon is removed; its history is kept"
  exit
fi
mkdir -p "$lib" "$links"
for program in "${programs[@]}"; do
  install -m 755 "$here/$program" "$lib/$program"
  ln -sf "$lib/$program" "$links/$program"
done
"$lib/hash-gordon" browser install
# WHY: a desktop entry gives these characters a meaning, so such a folder cannot be written in one
unsafe='["\\$`%[:cntrl:]]'
if [ "$start" = yes ] && [[ $lib =~ $unsafe ]]; then
  echo "it does not start at login: the folder $lib holds a character a login entry cannot"
elif [ "$start" = yes ]; then
  mkdir -p "$(dirname "$entry")"
  printf '[Desktop Entry]\nType=Application\nName=Hash Gordon\nExec="%s"\nTerminal=false\n' "$lib/hash-gordon-tray" > "$entry"
  echo "it starts in the taskbar at your next login; start it now with: hash-gordon-tray"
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
