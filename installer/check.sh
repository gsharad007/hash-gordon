#!/usr/bin/env bash
# usage: installer/check.sh <setup.exe> (installs and uninstalls for this user on Windows, or under wine, and fails on anything missing or left behind)
set -euo pipefail
setup=${1:?the setup program to check}
export MSYS2_ARG_CONV_EXCL='*'
run=()
home=${LOCALAPPDATA:-}
roaming=${APPDATA:-}
if command -v wine > /dev/null; then
  run=(wine)
  wineboot -i > /dev/null 2>&1
  home=$(winepath -u "$(wine cmd /c 'echo %LOCALAPPDATA%' 2> /dev/null | tr -d '\r')")
  roaming=$(winepath -u "$(wine cmd /c 'echo %APPDATA%' 2> /dev/null | tr -d '\r')")
fi
installed="$home/Programs/Hash Gordon"
shortcut="$roaming/Microsoft/Windows/Start Menu/Programs/Hash Gordon.lnk"
if command -v cygpath > /dev/null; then
  installed=$(cygpath -u "$installed")
  shortcut=$(cygpath -u "$shortcut")
fi
CURRENT='HKCU\Software\Microsoft\Windows\CurrentVersion'
START="$CURRENT\\Run"
LISTED="$CURRENT\\Uninstall\\HashGordon"
HOST='HKCU\Software\Mozilla\NativeMessagingHosts\hash_gordon'
MENU='HKCU\Software\Classes\Directory\shell\HashGordon\shell\02add\command'
PROGRAMS=(hash-gordon.exe hash-gordon-host.exe hash-gordon-watch.exe hash-gordon-tray.exe)

fail() {
  echo "installer: $*"
  exit 1
}

registered() {
  "${run[@]}" reg query "$@" > /dev/null 2>&1
}

# WHY: the uninstaller hands over to a copy of itself and returns before that has finished
gone() {
  for _ in $(seq 60); do
    [ -e "$installed" ] || registered "$LISTED" || return 0
    sleep 1
  done
  return 1
}

icon_stays() {
  local found
  mkdir -p "$(cygpath -u "$USERPROFILE")/Downloads"
  # WHY: setup has just started one, and a second only says that it is running
  taskkill /f /im hash-gordon-tray.exe > /dev/null || fail "setup did not start it"
  "$installed/hash-gordon-tray.exe" > /dev/null 2>&1 &
  sleep 20
  found=$(powershell -NoProfile -NonInteractive -Command "\$tray = (Get-Process hash-gordon-tray).Id; @(Get-CimInstance Win32_Process | Where-Object { \$_.ParentProcessId -eq \$tray -and \$_.CommandLine -like '*ContextMenuStrip*' }).Count" | tr -d '\r')
  taskkill /f /im hash-gordon-tray.exe > /dev/null
  [ "$found" = 1 ]
}

"${run[@]}" "$setup" /S /NOSTART || fail "setup ended with $?"
for program in "${PROGRAMS[@]}"; do
  [ -f "$installed/$program" ] || fail "$program was not installed"
done
registered "$HOST" || fail "the browser was not told of the app"
registered "$MENU" || fail "the right-click menu was not added"
[ -f "$shortcut" ] || fail "it is not in the Start menu"
registered "$LISTED" || fail "it is not listed among the installed programs"
! registered "$START" /v hash-gordon || fail "/NOSTART still set it to start"

# WHY: a second run is an upgrade over the first, and this one starts with Windows
"${run[@]}" "$setup" /S || fail "setup over an installed copy ended with $?"
registered "$START" /v hash-gordon || fail "it was not set to start"

# WHY: wine has no PowerShell, which draws the icon, so only real Windows can show that it stays
[ ${#run[@]} -gt 0 ] || icon_stays || fail "the taskbar icon's script did not stay running"

"${run[@]}" "$installed/uninstall.exe" /S || fail "uninstall ended with $?"
gone || fail "the uninstaller left $installed behind"
! registered "$HOST" || fail "the browser still knows the app"
! registered "$MENU" || fail "the right-click menu is still there"
[ ! -f "$shortcut" ] || fail "it is still in the Start menu"
! registered "$START" /v hash-gordon || fail "it is still set to start"
echo "installer: installs, upgrades and uninstalls cleanly"
