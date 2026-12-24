"""Every example of the developer guides (docs/guides) against a real `lbd` with the fake engine: the Python files,
the `lbctl` command files, and the quick start of each other library. The guides show these files as they are
(`ci/check_docs.py`)."""

from __future__ import annotations

import json
import os
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

import pytest
from conftest import Service, built_or_skip
from guide_network import EXIT_IP, IpService, Socks5, serve

REPO = Path(__file__).resolve().parents[3]
EXAMPLES = REPO / "docs" / "guides" / "examples"
PYTHON = sorted(path.name for path in EXAMPLES.glob("*.py"))
COMMANDS = sorted(path.name for path in EXAMPLES.glob("*.lbctl"))


@pytest.fixture
def guide(tmp_path):
    """A service of its own for one example, and a copy of the examples' folder to run in."""
    service = Service(tmp_path / "data", *built_or_skip())
    work = tmp_path / "work"
    shutil.copytree(EXAMPLES, work)
    process = service.start()
    yield service, work
    service.stop(process)


def run(service: Service, command: list[str], folder: Path, **variables: str) -> str:
    environment = {**os.environ, **service.variables, "PYTHONPATH": str(REPO / "clients" / "python"),
                   "PYTHONIOENCODING": "utf-8", **variables}
    done = subprocess.run(command, cwd=folder, env=environment, capture_output=True, text=True, encoding="utf-8",
                          errors="replace", timeout=180)
    assert done.returncode == 0, f"{command}\n{done.stdout}\n{done.stderr}"
    return done.stdout


def lbctl(service: Service) -> str:
    return str(service.lbd.with_name(service.lbd.name.replace("lbd", "lbctl")))


def answer(service: Service, folder: Path, *arguments: str):
    return json.loads(run(service, [lbctl(service), "--json", *arguments], folder))


@pytest.mark.parametrize("name", [name for name in PYTHON if name != "proxies.py"])
def test_python_example(guide, name):
    service, work = guide
    run(service, [sys.executable, str(EXAMPLES / name)], work)


def test_proxy_example(guide):
    """With a proxy that works: the service asks this computer's "what is my IP" service through it, and finds the
    address in the test database of places."""
    service, work = guide
    ip_service, proxy = serve(IpService), serve(Socks5)
    try:
        with service.connect() as browser:
            settings = browser.service.settings.get()
            settings["ip_check_services"] = [f"http://127.0.0.1:{ip_service.server_address[1]}/"]
            settings["geoip_database"] = str(REPO / "service/crates/io/lb-geo/tests/fixtures/city-test.mmdb")
            browser.service.settings.set(settings=settings)
        printed = run(service, [sys.executable, str(EXAMPLES / "proxies.py")], work,
                      GUIDE_PROXY=f"socks5://user:secret@127.0.0.1:{proxy.server_address[1]}")
        assert "works: True" in printed and EXIT_IP in printed, printed
        assert "status: running" in printed, printed
    finally:
        ip_service.shutdown()
        proxy.shutdown()


def command_line(service: Service, work: Path, line: str) -> None:
    """One line of a command file, as a reader would type it."""
    words = shlex.split(line)[1:]
    if "<package>" in words:
        words[words.index("<package>")] = answer(service, work, "extensions", "library")["packages"][0]["package"]
    if words[:2] == ["profiles", "get"]:
        for _ in range(600):
            if answer(service, work, *words)["status"] == "running":
                return
            time.sleep(0.1)
        raise AssertionError(f"not running: {line}")
    target = None
    if ">" in words:
        words, target = words[: words.index(">")], words[-1]
    printed = run(service, [lbctl(service), *words], work)
    if target:
        (work / target).write_text(printed, encoding="utf-8")


def change_settings(work: Path, comment: str) -> None:
    """A comment `In <file> set "<member>": <value>` is the edit a reader makes."""
    file, change = comment.removeprefix("# In ").split(" set ", 1)
    settings = json.loads((work / file).read_text(encoding="utf-8"))
    settings.update(json.loads("{" + change + "}"))
    (work / file).write_text(json.dumps(settings), encoding="utf-8")


@pytest.mark.parametrize("name", COMMANDS)
def test_command_example(guide, name):
    service, work = guide
    for line in (EXAMPLES / name).read_text(encoding="utf-8").splitlines():
        if line.startswith("# In "):
            change_settings(work, line)
        elif line.startswith("lbctl "):
            command_line(service, work, line)


def test_remote_access_program(guide):
    service, work = guide
    if shutil.which("node") is None:
        pytest.skip("node is not installed")
    settings = answer(service, work, "service", "settings")
    settings["remote_access"] = {"enabled": True}
    (work / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
    run(service, [lbctl(service), "service", "settings", "--set", "settings.json"], work)
    port = answer(service, work, "service", "remote-access")["listening"]["port"]
    token = answer(service, work, "service", "token")["token"]
    printed = run(service, ["node", str(EXAMPLES / "remote-access.ts")], work,
                  LUZARIX_URL=f"ws://127.0.0.1:{port}", LUZARIX_TOKEN=token)
    assert "running over the network" in printed


def test_go_quickstart(guide):
    service, work = guide
    if shutil.which("go") is None:
        pytest.skip("go is not installed")
    answer(service, work, "profiles", "create", "Shop")
    printed = run(service, ["go", "run", "./examples/quickstart"], REPO / "clients" / "go", GOTOOLCHAIN="local")
    assert "the page is open" in printed


def test_rust_quickstart(guide):
    """`cargo test --workspace` builds the example."""
    service, work = guide
    program = service.lbd.parent / "examples" / service.lbd.name.replace("lbd", "quickstart")
    if not program.exists() and not os.environ.get("CI"):
        pytest.skip("the Rust example is not built (cargo test -p luzarix-browser)")
    answer(service, work, "profiles", "create", "Shop")
    assert "the page is open" in run(service, [str(program)], work)
