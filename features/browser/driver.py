import json
import os
import shutil
import socket
import subprocess
import time
from http import HTTPStatus
from http.client import HTTPConnection
from pathlib import Path
from typing import Any

TRIES = 100
WAIT = 120


def free_port() -> int:
    with socket.socket() as held:
        held.bind(("127.0.0.1", 0))
        return int(held.getsockname()[1])


def program() -> str:
    folder = os.environ.get("GECKOWEBDRIVER")
    found = os.environ.get("GECKODRIVER") or (f"{folder}/geckodriver" if folder else shutil.which("geckodriver"))
    if not found:
        message = "geckodriver is not installed: set GECKODRIVER to it"
        raise SystemExit(message)
    return found


class Browser:
    def __init__(self, env: dict[str, str]) -> None:
        self.port = free_port()
        port = str(self.port)
        self.driver = subprocess.Popen([program(), "--port", port], env=env, stdout=subprocess.DEVNULL)
        self.session = ""

    def ask(self, method: str, path: str, body: dict[str, Any] | None = None) -> dict[str, Any]:
        connection = HTTPConnection("127.0.0.1", self.port, timeout=WAIT)
        data = None if body is None else json.dumps(body)
        connection.request(method, path, data, {"Content-Type": "application/json"})
        answer = connection.getresponse()
        said = json.loads(answer.read())
        connection.close()
        if answer.status != HTTPStatus.OK:
            message = f"geckodriver refused {path}: {said}"
            raise SystemExit(message)
        return said

    def ready(self) -> None:
        for _ in range(TRIES):
            try:
                self.ask("GET", "/status")
            except OSError:
                time.sleep(0.1)
            else:
                return

    def start(self, preferences: dict[str, Any]) -> None:
        options: dict[str, Any] = {"args": ["-headless"], "prefs": preferences}
        if binary := os.environ.get("FIREFOX"):
            options["binary"] = binary
        wanted = {"capabilities": {"alwaysMatch": {"moz:firefoxOptions": options, "pageLoadStrategy": "none"}}}
        self.ready()
        self.session = "/session/" + self.ask("POST", "/session", wanted)["value"]["sessionId"]

    def add(self, extension: Path) -> None:
        addon = {"path": str(extension), "temporary": True, "allowPrivateBrowsing": True}
        self.ask("POST", f"{self.session}/moz/addon/install", addon)

    def stop(self) -> None:
        if self.session:
            self.ask("DELETE", self.session)
        self.driver.terminate()
        self.driver.wait(timeout=WAIT)
