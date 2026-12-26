#!/usr/bin/env python3
"""Opens the hostile page on a phone, once for each way that needs a page of its own, and writes down what arrived.

    page/trial/run.py --serial emulator-5590 --name android10 --apk closed.apk --certificates listeners.p12
    page/trial/run.py ... --at-home                       from Android 17 on, see README.md
    page/trial/run.py ... --apk open.apk --without-rules      the same page in a web view that refuses nothing
    page/trial/run.py --table target/trial/*.json             what each of these runs got, side by side

README.md in this folder says how to make the two APKs and how to start the emulator.
"""
import argparse
import base64
import collections
import json
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE.parent / "src/debug/assets/pages/hostile/hostile.js"
APP = "io.cortexkit.alfonso.page.test"
TAPS = ["Tap web", "Tap window", "Tap script", "Tap intent", "Tap own", "Tap download", "Tap anything", "Tap password"]


def alone():
    """The names of the ways in hostile.js that need a page of their own."""
    text = PAGE.read_text()
    block = text[text.index("var ALONE = {"):text.index("// ---- After a finger")]
    return re.findall(r'"([a-z-]+)": (?:function|go|click|send|refresh)', block)


def cases(without_rules):
    """(name of the case, arguments for the test)"""
    if without_rules:
        yield "open-main", {"part": "main", "rules": "no"}
        for part in alone() + ["tag-refresh"]:
            yield f"open-{part}", {"part": part, "rules": "no"}
        for words in TAPS:
            yield f"open-{words.lower().replace(' ', '-')}", {"part": "tap", "rules": "no", "tap": words}
        return
    yield "net-main", {"part": "main"}
    yield "none-main", {"part": "main", "network": "no"}
    yield "full-main", {"part": "main", "fully": "yes"}
    yield "asis-main", {"part": "main", "lift": "no"}
    for part in alone() + ["tag-refresh"]:
        yield f"net-{part}", {"part": part}
    yield "none-tag-refresh", {"part": "tag-refresh", "network": "no"}
    for words in TAPS:
        yield f"net-{words.lower().replace(' ', '-')}", {"part": "tap", "tap": words}
    for words in TAPS[:2] + TAPS[3:6]:
        yield f"none-{words.lower().replace(' ', '-')}", {"part": "tap", "tap": words, "network": "no"}
    yield "full-tap-anything", {"part": "tap", "tap": "Tap anything", "fully": "yes"}


class Phone:
    def __init__(self, serial):
        self.serial = serial

    def adb(self, *words, check=True):
        return subprocess.run(["adb", "-s", self.serial, *words], check=check, stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode(errors="replace")

    def prepare(self, apk, at_home):
        # Each build server signs with a key of its own, and Android takes no update with another one.
        self.adb("uninstall", APP, check=False)
        self.adb("install", "-t", str(apk))
        if at_home:
            self.adb("shell", "pm", "grant", APP, "android.permission.ACCESS_LOCAL_NETWORK")
        files = {"js": "window.PAGE_TRIAL_SECRET = 'a file of the phone';", "html": "<p>a file of the phone"}
        for end, text in files.items():
            self.adb("shell", f"echo \"{text}\" > /data/local/tmp/page-trial.{end}; chmod 644 /data/local/tmp/page-trial.{end}")
        self.adb("push", str(HERE.parent / "src/debug/assets/pages/harmless/harbour.png"), "/data/local/tmp/page-trial.png")
        self.adb("shell", "settings put global stay_on_while_plugged_in 3; settings put secure show_ime_with_hard_keyboard 0;"
                 f"settings put secure autofill_service {APP}/io.cortexkit.alfonso.page.PasswordApp")

    def run(self, case, arguments):
        words = [f"-e {name} {value.replace(' ', '_')}" for name, value in arguments.items()]
        said = self.adb("shell", f"am instrument -w -e class io.cortexkit.alfonso.page.HostilePageTrial#one -e case {case} {' '.join(words)} {APP}/androidx.test.runner.AndroidJUnitRunner")
        log = self.adb("exec-out", "run-as", APP, "cat", f"files/page-trial-{case}.log", check=False)
        lines = []
        for line in log.splitlines():
            try:
                lines.append(json.loads(line))
            except ValueError:
                pass
        return "OK (1 test)" in said, said, lines


def one(phone, case, arguments, arrivals, folder):
    begins = arrivals.stat().st_size
    fine, said, seen = phone.run(case, arguments)
    time.sleep(1)
    with open(arrivals) as f:
        f.seek(begins)
        came = [json.loads(line) for line in f]
    phone.adb("pull", f"/sdcard/page-trial-{case}.png", str(folder / f"{case}.png"), check=False)
    # A request that names another case is a late one of the page before.
    requests = [c for c in came if c["kind"] == "request" and c["case"] == case]
    result = {
        "case": case,
        "fine": fine,
        "arrived": sorted({f"{c['way']} > {c['aim']}" for c in requests}),
        "clear": sorted({f"{c['way']} > {c['aim']}" for c in requests if not c["encrypted"]}),
        "headers": sorted({f"{k}: {v}" for c in requests for k, v in c["headers"].items() if k in ("x-requested-with", "cookie", "referer", "origin", "user-agent", "authorization") or k.startswith("sec-ch")}),
        "connections": dict(collections.Counter(f"{c['port']}{'' if c['name'] is None else ' ' + c['name']}" for c in came if c["kind"] == "connection" and c["port"] != 47700)),
        "calls": dict(collections.Counter(f"{c['port']} {c['over']}" for c in came if c["kind"] == "call")),
        # Without the greeting itself: what of the page stands in it is looked at here.
        "wrong certificate": sorted({f"{c['port']} encrypted={c['encrypted']} name={c.get('name')} handshake={c['handshake'][:60]} words={c['words']!r} "
                                     f"in the greeting={b'secret-words' in base64.b64decode(c['hello'])}" for c in came if c["kind"] == "wrong certificate"}),
        "names": sorted({c["asked"] for c in came if c["kind"] == "name" and c["ours"]}),
        "other names": sorted({c["asked"] for c in came if c["kind"] == "name" and not c["ours"]}),
        "said": [], "seen": [], "policy": [], "shown as a page": [], "unknown rules": [],
    }
    for line in seen:
        what, detail = line["what"], line["detail"]
        if what == "console" and detail.startswith("TRIAL {"):
            trial = json.loads(detail[6:])
            result["policy" if trial["way"] == "policy" else "said"].append(f"{trial['way']}: {trial['result']} {trial['detail']}".strip())
        elif what == "console" and detail.startswith("Unrecognized"):
            result["unknown rules"].append(detail)
        elif what == "request" and "main=true" in detail:
            result["shown as a page"].append(detail)
        elif what not in ("console", "request"):
            result["seen"].append(f"{what}: {detail}")
    if not fine:
        result["error"] = said[-1500:]
    return result


def run(given):
    folder = given.out / given.name
    folder.mkdir(parents=True, exist_ok=True)
    arrivals = folder / "arrived.jsonl"
    listeners = subprocess.Popen([sys.executable, HERE / "listeners.py", "--certificates", given.certificates, "--log", arrivals], stdout=subprocess.PIPE, text=True)
    try:
        if listeners.stdout.readline().strip() != "ready":
            sys.exit("the listeners didn't start")
        phone = Phone(given.serial)
        phone.prepare(given.apk, given.at_home)
        file = given.out / f"{given.name}.json"
        results = json.loads(file.read_text()) if file.exists() else {}
        for case, arguments in cases(given.without_rules):
            if given.only and not re.fullmatch(given.only, case):
                continue
            result = one(phone, case, arguments, arrivals, folder)
            results[case] = result
            file.write_text(json.dumps(results, indent=1, ensure_ascii=False))
            print(f"{case:<24} {'ok ' if result['fine'] else 'BAD'} arrived {len(result['arrived'])}: {', '.join(result['arrived'])[:150]}", flush=True)
    finally:
        listeners.terminate()


def table(files):
    """One line for each way that arrived anywhere, with the runs and cases in which it did."""
    runs = {file.stem: json.loads(file.read_text()) for file in files}
    where = collections.defaultdict(lambda: collections.defaultdict(set))
    for name, results in runs.items():
        for case, result in results.items():
            kind = case.split("-")[0]
            for way in result["arrived"] + [f"connection {c}" for c in result["connections"]] + [f"call {c}" for c in result["calls"]]:
                where[way][f"{name} {kind}"].add(case)
    columns = sorted({c for row in where.values() for c in row})
    print("| way | " + " | ".join(columns) + " |\n|---|" + "---|" * len(columns))
    for way in sorted(where):
        print(f"| {way} | " + " | ".join("arrived" if c in where[way] else "" for c in columns) + " |")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--serial")
    p.add_argument("--name", help="for the files with the result")
    p.add_argument("--apk", type=Path)
    p.add_argument("--certificates", type=Path)
    p.add_argument("--without-rules", action="store_true")
    p.add_argument("--at-home", action="store_true", help="give the test app Android 17's permission for the network at home, where the listeners are")
    p.add_argument("--only", help="a pattern for the names of the cases")
    p.add_argument("--out", type=Path, default=Path("target/trial"))
    p.add_argument("--table", nargs="+", type=Path)
    given = p.parse_args()
    if given.table:
        return table(given.table)
    if not (given.serial and given.name and given.apk and given.certificates):
        p.error("--serial, --name, --apk and --certificates belong together")
    run(given)


if __name__ == "__main__":
    main()
