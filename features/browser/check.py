# usage: python3 features/browser/check.py (after scripts/build-extension.sh: runs the extension in a real Firefox)
import hashlib
import json
import os
import queue
import shutil
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, ClassVar

from driver import Browser

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
SIZE = 100_000
TWICE = 2
WAIT = 90
EXPECTED: dict[str, Any] = {
    "normalWindow": "UNVERIFIED",
    "privateWindow": {"word": "UNVERIFIED", "incognito": True, "listed": False},
    "accepting": ["b.zip"],
}


def content(name: str) -> bytes:
    return hashlib.shake_256(name.encode()).digest(SIZE)


class Served(BaseHTTPRequestHandler):
    reports: ClassVar[queue.Queue[dict[str, Any]]] = queue.Queue()
    asked: ClassVar[list[str]] = []
    cookies: ClassVar[list[str]] = []

    def log_request(self, code: int | str = "-", size: int | str = "-") -> None:
        del code, size

    def send(self, body: bytes, headers: dict[str, str]) -> None:
        self.send_response(200)
        for name, value in {**headers, "Content-Length": str(len(body))}.items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self) -> None:
        name = self.path.lstrip("/")
        if name == "sign-in":
            page = b"<script>location.href = '/private.bin'</script>"
            self.send(page, {"Content-Type": "text/html", "Set-Cookie": "signed=in; Path=/"})
            return
        if name == "private.bin":
            self.cookies.append(self.headers.get("Cookie") or "")
        if not name.endswith(".bin"):
            self.send(b"", {})
            return
        self.asked.append(name)
        attached = {"Content-Disposition": f'attachment; filename="{name}"', "Cache-Control": "no-store"}
        self.send(content(name), {"Content-Type": "application/octet-stream", **attached})

    def do_POST(self) -> None:
        self.reports.put(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send(b"", {"Access-Control-Allow-Origin": "*"})


def prepared(work: Path, port: int) -> Path:
    built = ROOT / "dist/extension"
    if not built.is_dir():
        message = "run scripts/build-extension.sh first"
        raise SystemExit(message)
    extension = work / "extension"
    shutil.copytree(built, extension)
    scenarios = (HERE / "scenarios.js").read_text().replace("PORT", str(port))
    (extension / "scenarios.js").write_text(scenarios)
    manifest = json.loads((extension / "manifest.json").read_text())
    manifest["background"]["scripts"].append("scenarios.js")
    (extension / "manifest.json").write_text(json.dumps(manifest))
    return extension


def preferences(downloads: Path) -> dict[str, Any]:
    return {
        "browser.download.folderList": 2,
        "browser.download.dir": str(downloads),
        "browser.download.useDownloadDir": True,
        "browser.download.always_ask_before_handling_new_types": False,
        "extensions.originControls.grantByDefault": True,
        "network.proxy.type": 0,
    }


def reported() -> dict[str, Any]:
    found: dict[str, Any] = {}
    while len(found) < len(EXPECTED):
        try:
            one = Served.reports.get(timeout=WAIT)
        except queue.Empty:
            break
        found[one["name"]] = one["body"]
    return found


def differences(found: dict[str, Any], downloads: Path) -> list[str]:
    wrong = [f"{name}: {found.get(name)!r}, not {want!r}" for name, want in EXPECTED.items() if found.get(name) != want]
    for name in ("normal.bin", "private.bin"):
        saved = downloads / name
        if not saved.is_file() or saved.read_bytes() != content(name):
            wrong.append(f"{name} was not saved whole")
        if Served.asked.count(name) != TWICE:
            wrong.append(f"{name} was asked for {Served.asked.count(name)} times, not twice")
    if Served.cookies != ["signed=in"] * 2:
        wrong.append(f"private.bin was asked for with the cookies {Served.cookies}")
    return wrong


def checked(work: Path, port: int) -> list[str]:
    downloads = work / "Downloads"
    downloads.mkdir()
    env = {name: value for name, value in os.environ.items() if "proxy" not in name.lower()}
    browser = Browser({**env, "HOME": str(work)})
    try:
        browser.start(preferences(downloads))
        browser.add(prepared(work, port))
        return differences(reported(), downloads)
    finally:
        browser.stop()


def main() -> int:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Served)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as work:
        wrong = checked(Path(work), server.server_address[1])
    server.shutdown()
    print("\n".join(wrong) or f"browser: {len(EXPECTED)} scenarios pass in Firefox")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
