#!/usr/bin/env python3
"""Measures the finished app on one phone and compares it with the limits that were set before anything was built.

    source scripts/android-env.sh
    scripts/measure-app.py --apk target/measured.apk target/measured/poco

The package is a release build with invented computers, see "How fast it is" in README.md. Everything else goes over `adb`, so nothing but
the app itself runs on the phone.

It can be stopped at any moment, also with Ctrl+C, and started again with the same folder: what is complete stays, and the rest goes on. At the
end, and after each stop, the phone has its own settings back. If the cable came off first: `scripts/measure-app.py --give-back FOLDER`.

Each run of a scene has a folder of its own with every single frame. `report.md` in the folder is written anew after each scene.

What the words in the report mean:

- **Late:** a frame took longer than the time that Android itself gave it (Android 12 and newer), or than the display shows one picture.
- **Two late frames in a row:** a late frame directly after a late one. Three in a row count twice.
- **Longest gap:** the longest time in which the picture stood still although a new one was wanted. A rest, in which nothing asks for a frame, is
  no gap. So a page that forgets to ask for frames isn't caught by this number. Watch the scenes once.
"""
import argparse
import hashlib
import json
import math
import os
import re
import shutil
import signal
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path

# A folder of compiled files beside the scripts would count as a change that isn't committed.
sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parent.parent
APP = "io.cortexkit.alfonso.measured"
SIGNALS = f"{APP}/io.cortexkit.alfonso.measured.Signals"
PROFILES = f"{APP}/androidx.profileinstaller.ProfileInstallReceiver"

RUNS = 5
# A warm phone lowers its speed by itself. A scene begins when the battery is this cool, or after the longest wait.
COOL = 32.0
LONGEST_WAIT_S = 20 * 60
REST_S = 60
# After this the page stands still, also on the weakest phone.
SETTLE_S = 1.5
NOTHING = "a simulated phone, means nothing"

# The Fonso with the long chat, see rust/phone-demo/src/test_world/long.
LONG = "Amber"
MESSAGES = 10_000
# Every line in the chats of that world has a number of its own: in brackets after a sentence, and without them in code and in tables, which can fill the
# whole display. It ends with the message in five digits and its line in two.
MARK = re.compile(r"(?<![\w-])\d{1,3}(\d{5})\d{2}(?!\w)")

# What each reply ends with, and how long it takes.
REPLIES = {
    "quick": ("The draft is ready to share", 3.1),
    "tools": ("for clear weather", 10.0),
    "long": ("around the same finish time", 10.0),
    "correction": ("in full", 4.5),
}


class Failed(Exception):
    """This run doesn't count: the page didn't show what it should."""


class NoPhone(Exception):
    """Nothing can go on: the phone is gone, or it refuses something."""


# ---- What is worked out from the frames ----


class Frames:
    """The frames of one recording, or of several that belong to one run. Times are in nanoseconds."""

    def __init__(self, text):
        self.notes, self.frames = {}, []
        for line in text.splitlines():
            if line.startswith("# "):
                name, _, value = line[2:].partition("=")
                self.notes[name] = value
            elif line[:1].isdigit():
                self.frames.append(tuple(int(value) for value in line.split(",")))
        self.frames.sort()
        self.period = 1e9 / float(self.notes.get("display_rate") or 60)

    @property
    def is_whole(self):
        """Android has reported every frame. Otherwise the lost ones may be the late ones."""
        return self.notes.get("lost") == "0"

    def late(self):
        """For each frame, whether it was finished after it was due."""
        return [total > (deadline if deadline > 0 else self.period) for _, total, deadline in self.frames]

    def late_count(self):
        return sum(self.late())

    def in_time_percent(self):
        return 100 * (1 - self.late_count() / len(self.frames)) if self.frames else 100.0

    def late_pairs(self):
        """How often a late frame came directly after a late one. Three in a row are two."""
        late = self.late()
        return sum(1 for before, now in zip(late, late[1:]) if before and now)

    def longest_gap_ms(self):
        """The longest time in which the picture stood still although a new one was wanted.

        While something moves, frames follow each other, and the gap is the time between two finished ones. After a rest there is nothing to
        wait for before the frame is asked for, so there the gap is the frame itself.
        """
        longest, before = 0, None
        for asked, total, _ in self.frames:
            finished = asked + total
            gap = total
            if before is not None and asked - max(before) <= 1.5 * self.period:
                gap = max(total, finished - before[1])
            longest = max(longest, gap)
            before = (asked, finished)
        return longest / 1e6

    def values(self):
        return {
            "frames": len(self.frames), "whole": self.is_whole, "late": self.late_count(), "in_time": self.in_time_percent(),
            "pairs": self.late_pairs(), "gap_ms": self.longest_gap_ms(), "display_rate": float(self.notes.get("display_rate") or 0),
        }


def together(parts):
    """The numbers of one run that was recorded in several parts."""
    frames = sum(part["frames"] for part in parts)
    late = sum(part["late"] for part in parts)
    return {
        "frames": frames, "whole": all(part["whole"] for part in parts), "late": late, "in_time": 100 * (1 - late / frames) if frames else 100.0,
        "pairs": sum(part["pairs"] for part in parts), "gap_ms": max(part["gap_ms"] for part in parts), "display_rate": parts[0]["display_rate"],
    }


def ticks_of(stat):
    """How long a process or a thread has worked, in Android's ticks of 10 ms, from its line in /proc. Its name can have brackets and spaces."""
    parts = stat.rpartition(")")[2].split()
    return int(parts[11]) + int(parts[12])


def worked(begin, end):
    """How long the app has worked between two looks of `work_of`, and how much of that were its invented computers, in milliseconds.

    Android's ticks are coarse, and a thread that works for less than one can be missed for ever. The numbers of the single threads are exact, but
    they go when a thread ends. So the larger of the two counts.
    """
    ticks = 10 * (end["ticks"] - begin["ticks"])
    threads = {thread: ns - begin["threads"].get(thread, ("", 0))[1] for thread, (_, ns) in end["threads"].items()}
    world = sum(ns for thread, ns in threads.items() if end["threads"][thread][0] == "demo-world")
    return {"worked_ms": max(ticks, sum(threads.values()) / 1e6), "world_ms": world / 1e6}


def work_in(text):
    """What the phone says of the work of a process: its line in /proc, and then one line for each thread, with its place, times and name."""
    stat, *lines = text.splitlines()
    threads = {}
    for line in lines:
        place, ns, _, _, name = line.split(" ", 4)
        threads[place] = (name, int(ns))
    return {"ticks": ticks_of(stat), "threads": threads}


def message_of(text):
    """The number of the message to which a text on the page belongs. None for a text that isn't one of the chat's own."""
    found = MARK.search(text)
    return int(found[1]) if found else None


# ---- The limits ----


class Limit:
    """One line of the report.

    `value` takes the number out of the values of a run, `keeps` says whether it is within the limit, and `worse` finds the worst of several.
    A limit without `keeps` is only told.
    """

    def __init__(self, what, scene, value, limit="–", keeps=None, form="{:.0f}", worse=max, needs_all_frames=False):
        self.what, self.scene, self.value, self.limit = what, scene, value, limit
        self.keeps, self.form, self.worse, self.needs_all_frames = keeps, form, worse, needs_all_frames

    def cells(self, runs, wanted, simulated):
        """What the runs gave, the worst of them, and the verdict."""
        done = [run["values"] for run in runs if run.get("ok")]
        values = [self.value(run) for run in done if self.value(run) is not None]
        if not values:
            why = next((run["why"] for run in reversed(runs) if run.get("why")), None)
            return "–", "–", f"not measured{': ' + why if why else ''}"
        shown = ", ".join(self.form.format(value) for value in values)
        worst = self.worse(values)
        if simulated:
            verdict = NOTHING
        elif self.keeps is None:
            verdict = "no limit"
        elif not self.keeps(worst):
            verdict = "**missed**"
        elif self.needs_all_frames and not all(run["whole"] for run in done):
            verdict = "not measured: Android lost frames"
        elif len(values) < wanted:
            verdict = f"not measured: only {len(values)} of {wanted} runs"
        else:
            verdict = "passed"
        return shown, self.form.format(worst), verdict


def of_frames(title, scene, strict):
    """The questions about the frames of a scene. `strict` is one for which the design sets all three limits."""
    def one(what, name, limit, keeps, form, worse=max):
        return Limit(f"{title}: {what}", scene, lambda run: run[name], limit if strict else "–", keeps if strict else None, form, worse, True)

    return [
        one("frames in time", "in_time", "99 %", lambda value: value >= 99, "{:.2f} %", min),
        one("longest gap", "gap_ms", "50 ms", lambda value: value <= 50, "{:.1f} ms"),
        one("two late frames in a row", "pairs", "never", lambda value: value == 0, "{:.0f}"),
    ]


def of_reply(title, scene):
    lost = Limit(f"{title}: late frames", scene, lambda run: run["late"], "none", lambda value: value == 0, needs_all_frames=True)
    return [lost, *of_frames(title, scene, strict=False)]


def of_rest(title, scene):
    return [
        Limit(f"{title}, {REST_S} s of rest: frames", scene, lambda run: run["frames"], "none", lambda value: value == 0, needs_all_frames=True),
        # "Nearly none" needs a number: one part in a hundred of one processor.
        Limit(f"{title}, {REST_S} s of rest: time on the processor", scene, lambda run: run["worked_ms"], f"{REST_S * 10} ms", lambda value: value <= REST_S * 10, "{:.0f} ms"),
        Limit(f"{title}, {REST_S} s of rest: the invented computers' part of that", scene, lambda run: run["world_ms"], form="{:.0f} ms"),
    ]


def limits():
    start, tap = "Start until the last known home page shows", "Opening a saved chat"
    seconds = "{:.0f} ms"
    return [
        Limit(f"{start}, with the start profile", "start-with-profile", lambda run: run["home_ms"], "1.5 s", lambda value: value <= 1500, seconds),
        Limit(f"{start}, without it", "start-without-profile", lambda run: run["home_ms"], "1.5 s", lambda value: value <= 1500, seconds),
        Limit(f"{tap}: until its words show, from the finger leaving the glass", "open", lambda run: run["from_lift_ms"], "0.3 s", lambda value: value <= 300, seconds),
        Limit(f"{tap}: the same from the finger's first touch", "open", lambda run: run["from_touch_ms"], form=seconds),
        Limit(f"{tap}: longest block of the drawing thread", "open", lambda run: run["block_ms"], "100 ms", lambda value: value <= 100, seconds),
        *of_frames("Scrolling the chat", "scroll", strict=True),
        *of_frames("Scrubbing the dock", "dock", strict=True),
        *(line for name in REPLIES for line in of_reply(f"Reply `{name}`", f"reply-{name}")),
        *of_reply("Reply `long`, scrolled up", "reply-scrolled-up"),
        *of_frames("Keyboard, ten times", "keyboard", strict=False),
        Limit("Keyboard, ten times: so far from its place the chat stands afterwards", "keyboard", lambda run: run["moved_px"], form="{:.0f} pixels"),
        Limit("Memory with home and one long chat open, after the long scroll", "memory", lambda run: run["memory_mb"], "200 MB", lambda value: value <= 200, "{:.0f} MB"),
        *of_rest("Home", "rest-home"),
        *of_rest("Chat", "rest-chat"),
    ]


def report(phone, scenes, wanted):
    """The page with all limits. `scenes` has the runs of each scene by its name, those with the largest letters with `large-` before it."""
    simulated = phone["simulated"]
    out = ["# How fast the app is", ""]
    if simulated:
        out += ["**This was a simulated phone. No number here says anything about speed.**", ""]
    out += [
        f"- Phone: {phone['maker']} {phone['model']}, {phone['processor'] or 'unknown processor'}, {phone['memory']}",
        f"- Android {phone['android']} (API {phone['api']}), build {phone['build']}, security patch {phone['patch']}",
        f"- App: {phone['version']}, SHA-256 of the package {phone['package'][:16]}, measured with the scripts of commit {phone['commit']}",
        f"- Detail of the chat: {phone['level']}",
    ]
    all_runs = [run for runs in scenes.values() for run in runs]
    celsius = [run[when] for run in all_runs for when in ("celsius_before", "celsius_after") if isinstance(run.get(when), (int, float))]
    if celsius:
        out.append(f"- Battery during the scenes: {min(celsius):.1f} to {max(celsius):.1f} °C")
    rates = sorted({run["values"]["display_rate"] for run in all_runs if run.get("ok") and run["values"].get("display_rate")})
    if any(abs(rate - 60) > 1 for rate in rates):
        out.append(f"- **The display ran at {', '.join(f'{rate:g}' for rate in rates)} pictures in a second and not at 60.**")
    if int(phone["api"]) < 31:
        out.append("- This Android doesn't say when a frame was due. So one is late here when it took longer than the display shows a picture.")
    first = next((run["values"] for run in scenes.get("first", []) if run.get("ok")), None)
    if first:
        lines = f"the first page showed after {first['home_ms']:.0f} ms, and the long chat {first['from_touch_ms']:.0f} ms after the finger's first touch"
        out.append(f"- The very first time, with nothing kept on the phone: {lines}{' (' + NOTHING + ')' if simulated else ''}")
    for title, before, runs in (("Every scene five times" if wanted == 5 else f"Every scene, {wanted} times", "", wanted), ("Once more with the largest letters", "large-", 1)):
        out += ["", f"## {title}", "", "| What | Limit | Every run | The worst | |", "|---|---|---|---|---|"]
        for line in limits():
            cells = line.cells(scenes.get(before + line.scene, []), runs, simulated)
            out.append("| " + " | ".join([line.what, line.limit, *cells]) + " |")
    again = [f"- {name}, run {at}: {why}" for name, runs in sorted(scenes.items()) for at, run in enumerate(runs, 1) for why in run.get("again", [])]
    if again:
        out += ["", "## Runs that were made anew", "", *again]
    return "\n".join(out) + "\n"


# ---- The phone ----


class Phone:
    def __init__(self, serial):
        self.serial = serial
        self.size = None

    def adb(self, *arguments, check=True, timeout=120):
        try:
            done = subprocess.run(["adb", "-s", self.serial, *map(str, arguments)], capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired as slow:
            raise NoPhone(f"the phone doesn't answer: adb {' '.join(map(str, arguments))[:200]}") from slow
        out, error = (part.decode("utf-8", "replace") for part in (done.stdout, done.stderr))
        if re.search(r"device (?:'[^']*' not found|offline|unauthorized)|no devices", error):
            raise NoPhone(error.strip())
        if check and done.returncode:
            raise Failed(f"adb {' '.join(map(str, arguments))[:200]}: {(error or out).strip()[:300]}")
        return out.strip()

    def shell(self, command, **options):
        return self.adb("shell", command, **options)

    def prop(self, name):
        return self.shell(f"getprop {name}")

    def temperature(self):
        found = re.search(r"temperature: (-?\d+)", self.shell("dumpsys battery"))
        return int(found[1]) / 10 if found else math.nan

    # ---- What is on the page ----

    def nodes(self):
        """Every thing with words that TalkBack finds: the words, and left, top, right and bottom."""
        for _ in range(6):
            out = self.adb("exec-out", "uiautomator", "dump", "/dev/tty", check=False)
            begin, end = out.find("<?xml"), out.rfind("</hierarchy>")
            if begin >= 0 and end > begin:
                return nodes_in(out[begin:end + 12])
            time.sleep(0.7)
        raise Failed("Android can't say what is on the page, because it never stands still")

    def find(self, text, within=8):
        """The place of what has these words, or else of what has them among others."""
        until = time.monotonic() + within
        while True:
            all_ = self.nodes()
            for fits in (lambda words: words == text, lambda words: text.lower() in words.lower()):
                for words, *place in all_:
                    if fits(words):
                        return place
            if time.monotonic() > until:
                raise Failed(f"\"{text}\" isn't on the page. There is: {', '.join(repr(words[:40]) for words, *_ in all_[:12])}")
            time.sleep(0.4)

    def has(self, text):
        return any(text.lower() in words.lower() for words, *_ in self.nodes())

    def tap(self, place):
        left, top, right, bottom = place
        self.shell(f"input tap {(left + right) // 2} {(top + bottom) // 2}")

    def is_keyboard_open(self):
        return "mInputShown=true" in self.shell("dumpsys input_method")

    # ---- The app ----

    def signal(self, do, **more):
        words = " ".join(f"--es {name} {value}" for name, value in {"do": do, **more}.items())
        said = self.shell(f"am broadcast -n {SIGNALS} {words}")
        found = re.search(r'data="([^"]*)"', said)
        return found[1] if found else None

    def wants(self, do, **more):
        answer = self.signal(do, **more)
        if answer is None:
            raise Failed(f"the app doesn't do \"{do}\" {more or ''}")
        return answer

    def entry(self):
        """The name of the app in the launcher, which is that of its icon's color."""
        said = self.shell(f"cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER {APP}")
        return next((line for line in said.splitlines() if line.startswith(APP + "/")), None)

    def ends_app(self):
        self.shell(f"am force-stop {APP}")
        for _ in range(20):
            if not self.shell(f"pidof {APP}", check=False):
                return
            time.sleep(0.2)
        raise Failed("the app doesn't end")

    def starts_app(self):
        """Starts it as a tap in the launcher does. Returns how long it took until its first frame, in milliseconds, as Android says it."""
        entry = self.entry()
        if entry is None:
            raise NoPhone(f"{APP} isn't installed, or has no icon")
        said = self.shell(f"am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n {entry}")
        found = re.search(r"TotalTime: (\d+)", said)
        if not found:
            raise Failed(f"Android doesn't say how long the start took: {said[:300]}")
        return int(found[1])

    def home_ms(self, first_frame_ms):
        """How long the start took until the home page showed."""
        for _ in range(60):
            after = self.signal("home")
            if after is not None:
                return first_frame_ms + int(after) / 1e6
            time.sleep(0.25)
        raise Failed("the home page never showed")

    def pid(self):
        found = self.shell(f"pidof {APP}", check=False).split()
        if not found:
            raise Failed("the app has ended by itself")
        return found[0]


def nodes_in(text):
    """The things with words in Android's description of a page."""
    found = []
    for node in ET.fromstring(text).iter("node"):
        words = node.get("content-desc") or node.get("text")
        if words and node.get("package") == APP:
            left, top, right, bottom = map(int, re.findall(r"-?\d+", node.get("bounds")))
            if right > left and bottom > top:
                found.append((words, left, top, right, bottom))
    return found


def work_of(phone, pid):
    """How long the app has worked so far."""
    return work_in(phone.shell(
        f"cat /proc/{pid}/stat; for t in /proc/{pid}/task/*; do read -r name < $t/comm && read -r times < $t/schedstat && echo \"$t $times $name\"; done", check=False,
    ))


class Settings:
    """Sets the phone up for measuring and puts everything back in the end."""

    WANTED = {
        "system screen_brightness_mode": "0",
        "system screen_brightness": "120",
        "system accelerometer_rotation": "0",
        "system user_rotation": "0",
        "system font_scale": "1.0",
        "global stay_on_while_plugged_in": "7",
        # Somebody who develops apps has often switched these off, and then nothing moves.
        "global window_animation_scale": "1",
        "global transition_animation_scale": "1",
        "global animator_duration_scale": "1",
        # A simulated phone has the keys of the computer and shows no others by itself.
        "secure show_ime_with_hard_keyboard": "1",
    }
    # Android's numbers for "do not disturb", and what the command calls them.
    QUIET = {"0": "off", "1": "priority", "2": "none", "3": "alarms"}

    def __init__(self, phone, keep):
        self.phone, self.keep = phone, keep

    def __enter__(self):
        # A run that was killed can't put anything back, so what the phone had is written down first.
        if not self.keep.exists():
            before = {name: self.phone.shell(f"settings get {name}") for name in self.WANTED}
            before["quiet"] = self.phone.shell("settings get global zen_mode")
            self.keep.write_text(json.dumps(before, indent=2) + "\n")
        try:
            for name, value in self.WANTED.items():
                self.phone.shell(f"settings put {name} {value}")
            # Nothing may ring in the middle of a scene. The network stays: without it the app shows that the phone is offline, which isn't what is measured.
            self.phone.shell("cmd notification set_dnd none", check=False)
        except BaseException:
            self.give_back()
            raise
        return self

    def __exit__(self, *_):
        self.give_back()

    def give_back(self):
        if not self.keep.exists():
            return
        # A second Ctrl+C must not cut this off in the middle.
        old = signal.signal(signal.SIGINT, signal.SIG_IGN)
        try:
            before = json.loads(self.keep.read_text())
            self.phone.shell(f"cmd notification set_dnd {self.QUIET.get(before.pop('quiet'), 'off')}", check=False)
            for name, value in before.items():
                self.phone.shell(f"settings delete {name}" if value == "null" else f"settings put {name} {value}")
            self.keep.unlink()
        except (NoPhone, Failed) as error:
            print(f"the phone still has the settings for measuring: {error}\nOnce it is back: scripts/measure-app.py --give-back {self.keep.parent}", file=sys.stderr)
        finally:
            signal.signal(signal.SIGINT, old)


# ---- The scenes ----


class Stage:
    """One run of a scene, with everything that a person's hand does in it.

    Looking at the page costs the app time, because Android then asks it for all of its parts. So it's looked at before and after a recording, and in
    between the hand only touches places that are known already.
    """

    def __init__(self, phone, folder):
        self.phone, self.folder = phone, folder
        found = re.findall(r"\d+", phone.shell("wm size"))[-2:]
        self.wide, self.high = map(int, found)

    def rest(self, seconds=SETTLE_S):
        time.sleep(seconds)

    def picture(self, name):
        """For whoever wants to see what the phone showed."""
        with open(self.folder / f"{name}.png", "wb") as file:
            subprocess.run(["adb", "-s", self.phone.serial, "exec-out", "screencap", "-p"], stdout=file, timeout=60)

    def begins(self):
        """The app anew, with the home page of the Fonso with the long chat."""
        self.phone.shell("input keyevent WAKEUP")
        self.phone.ends_app()
        self.phone.home_ms(self.phone.starts_app())
        self.rest()
        self.goes_to_long()

    def goes_home(self):
        """From a chat or a sheet back to the board."""
        for _ in range(4):
            words = [node[0] for node in self.phone.nodes()]
            if "Filter" in words:
                if "Your phone is offline." in words:
                    raise Failed("the phone is offline, and the app shows that. It needs a network, although it talks to nobody")
                return
            self.phone.shell("input keyevent BACK")
            self.rest(0.8)
        raise Failed("the home page doesn't come back")

    def dock(self):
        """The place of the dock, and who is in its middle. It's the lowest thing on the home page, over the whole width."""
        wide = [node for node in self.phone.nodes() if node[1] < self.wide / 10 and node[3] > self.wide * 0.9 and node[2] > self.high * 0.6]
        if not wide:
            raise Failed("there's no dock on the page")
        words, *place = max(wide, key=lambda node: node[2])
        return re.split(r"[,.]", words)[0], place

    def goes_to_long(self):
        """Turns the dock until the Fonso with the long chat is in the middle. An app that is started anew shows whom it has shown last."""
        self.goes_home()
        name, (left, top, right, bottom) = self.dock()
        middle, step = (top + bottom) // 2, (right - left) // 7

        def turns(begin, end, ms):
            self.phone.shell(f"input swipe {begin} {middle} {end} {middle} {ms}")
            self.rest(1.2)
            return self.dock()[0]

        # The app puts whoever was active last to the right of the one that it shows. If that isn't enough, it's looked for from the left end on.
        if name != LONG:
            name = turns(right - 2 * step, right - 3 * step, 600)
        if name != LONG:
            before = None
            while name != before:
                before, name = name, turns(left + step, right - step, 120)
            for _ in range(40):
                if name == LONG:
                    break
                name = turns(right - 2 * step, right - 3 * step, 600)
        if name != LONG:
            raise Failed(f"{LONG} isn't in the dock")

    def opens_chat(self):
        self.phone.shell(self.to_chat())
        self.rest(2.0)
        self.chat()

    def to_chat(self):
        """The one way from the board to its chat: the page is pushed aside."""
        return f"input swipe {int(self.wide * 0.85)} {self.high // 2} {int(self.wide * 0.15)} {self.high // 2} 100"

    def chat(self):
        """The rows of the chat in sight, as (words, left, top, right, bottom). Fails when there's none."""
        until = time.monotonic() + 5
        while True:
            all_ = self.phone.nodes()
            rows = [node for node in all_ if MARK.search(node[0])]
            if rows:
                return rows
            # Android can give the page while it's being made anew, and then most of it is missing.
            if time.monotonic() > until:
                raise Failed(f"no message of the chat is on the page. There is: {', '.join(repr(words[:40]) for words, *_ in all_[:8]) or 'nothing'}")
            time.sleep(0.5)

    def newest(self):
        """The highest number of a message in sight."""
        return max((number for number in (message_of(words) for words, *_ in self.chat()) if number), default=0)

    def records(self, name, act, **scene):
        """Records what happens while `act` runs. Returns the values, and the notes of the app."""
        self.phone.wants("start", **scene)
        act()
        path = self.phone.wants("stop")
        text = self.phone.shell(f"cat {path}")
        (self.folder / f"{name}.csv").write_text(text + "\n")
        frames = Frames(text)
        return frames.values(), frames.notes

    def throws(self, up, times=10):
        """Hard throws over half of the chat. The next one comes while the page still rolls."""
        x, high, low = self.wide // 2, int(self.high * 0.3), int(self.high * 0.7)
        begin, end = (high, low) if up else (low, high)
        self.phone.shell(f"for i in $(seq {times}); do input swipe {x} {begin} {x} {end} 64; sleep 0.35; done")
        self.rest()


def moved(values):
    if not values["frames"]:
        raise Failed("the app drew no frame, so nothing has moved")
    return values


def first(stage, given):
    """The very first start, and what a person does once: the level of the chat."""
    phone = stage.phone
    phone.ends_app()
    phone.shell(f"pm clear {APP}")
    values = {"home_ms": phone.home_ms(phone.starts_app())}
    stage.rest(4)
    # The page about approvals comes once before the home page.
    for button in ("Later", "Not now"):
        if any(words == button for words, *_ in phone.nodes()):
            phone.tap(phone.find(button))
            stage.rest(2)
    stage.goes_to_long()
    values.update(opening(stage))
    phone.tap(phone.find("Chat detail"))
    stage.rest()
    phone.tap(phone.find(given.level.capitalize()))
    stage.rest()
    phone.shell("input keyevent BACK")
    stage.rest(3)
    stage.chat()
    # What the core keeps of a chat is written some time after the last change.
    stage.goes_home()
    stage.rest(35 if not given.quick else 5)
    phone.shell("input keyevent HOME")
    stage.rest(3)
    return values


def start(stage, given):
    values = {"home_ms": 0.0}
    phone = stage.phone
    # Whatever the app has to write is written when somebody leaves it.
    phone.shell("input keyevent HOME")
    stage.rest(1)
    phone.ends_app()
    stage.rest(1)
    values["home_ms"] = phone.home_ms(phone.starts_app())
    stage.picture("home")
    stage.rest()
    name, _ = stage.dock()
    if name != LONG:
        raise Failed(f"the home page shows {name} and not {LONG}, who was shown last")
    return values


def opening(stage):
    values, notes = stage.records("open", lambda: (stage.phone.shell(stage.to_chat()), stage.rest(2.5)), scene="chat")
    touched, lifted, shown, block = (int(notes.get(name, 0)) for name in ("touched_ns", "lifted_ns", "shown_ns", "longest_block_ns"))
    if not touched or not lifted or not shown:
        raise Failed("the words of the chat never came onto the display" if touched else "the touch didn't arrive")
    # The chat begins to open while the finger still moves, so on a fast phone its words can be there before the finger has left.
    return {**moved(values), "from_touch_ms": (shown - touched) / 1e6, "from_lift_ms": max(0, shown - lifted) / 1e6, "block_ms": block / 1e6}


def opens(stage, given):
    stage.begins()
    values = opening(stage)
    stage.picture("chat")
    stage.chat()
    return values


def scroll(stage, given):
    stage.begins()
    stage.opens_chat()
    begin = stage.newest()
    stage.rest()
    up, _ = stage.records("up", lambda: stage.throws(up=True))
    top = stage.newest()
    if top > begin - 30:
        raise Failed(f"ten throws led only from message {begin} to {top}")
    stage.rest()
    down, _ = stage.records("down", lambda: stage.throws(up=False))
    end = stage.newest()
    if end <= top:
        raise Failed(f"ten throws down led from message {top} to {end}")
    return {**together([moved(up), moved(down)]), "from_message": begin, "to_message": top}


def dock(stage, given):
    stage.begins()
    name, (left, top, right, bottom) = stage.dock()
    # A finger that begins at the edge of the display means "back".
    west, east, middle = left + (right - left) // 8, right - (right - left) // 8, (top + bottom) // 2
    ways = " ; ".join(f"input swipe {a} {middle} {b} {middle} 1500" for a, b in [(east, west), (west, east)] * 2 + [(east, west)])
    values, _ = stage.records("dock", lambda: (stage.phone.shell(ways), stage.rest()))
    now, _ = stage.dock()
    if now == name or not stage.phone.has(now):
        raise Failed("the page doesn't follow the finger on the dock")
    stage.picture("dock")
    return moved(values)


def reply(script, stage, given):
    last, seconds = REPLIES[script]
    stage.begins()
    stage.opens_chat()
    before = {words for words, *_ in stage.chat()}
    stage.rest()

    def act():
        stage.phone.wants("play", reply=script)
        stage.rest(seconds + SETTLE_S)

    values, _ = stage.records("reply", act)
    stage.picture("reply")
    if not any(last in words and words not in before for words, *_ in stage.chat()):
        raise Failed(f"the end of the reply isn't on the page: \"{last}\"")
    return moved(values)


def reply_scrolled_up(stage, given):
    last, seconds = REPLIES["long"]
    stage.begins()
    stage.opens_chat()
    # Slow enough that nothing rolls on.
    x, high, low = stage.wide // 2, int(stage.high * 0.3), int(stage.high * 0.7)
    stage.phone.shell(f"for i in 1 2 3 4; do input swipe {x} {high} {x} {low} 900; sleep 0.4; done")
    stage.rest(2)
    before = stage.chat()
    stage.rest()

    def act():
        stage.phone.wants("play", reply="long")
        stage.rest(seconds + SETTLE_S)

    values, _ = stage.records("reply", act)
    after = stage.chat()
    if before != after:
        other = next((f"{a[0][:40]!r} at {a[1:]} is {b[0][:40]!r} at {b[1:]}" for a, b in zip(before, after) if a != b), "one more or less")
        raise Failed(f"a row moved under the reader: {other}")
    stage.phone.tap(stage.phone.find("Back to newest messages"))
    stage.rest(2)
    if not any(last in words for words, *_ in stage.chat()):
        raise Failed("the reply isn't below the reader")
    # The best page draws nothing at all here, so no frame is right, too.
    return values


def keyboard(stage, given):
    phone = stage.phone
    stage.begins()
    stage.opens_chat()
    field = phone.find(f"Message {LONG}")
    before = stage.chat()
    last, *_, bottom = max(before, key=lambda row: row[4])
    gap = field[1] - bottom
    # The keyboard is an app of its own, which takes long to start for the first time.
    phone.tap(field)
    stage.rest(4)
    if not phone.is_keyboard_open():
        raise Failed("the keyboard doesn't open")
    phone.shell("input keyevent BACK")
    stage.rest()
    x, y = (field[0] + field[2]) // 2, (field[1] + field[3]) // 2
    act = f"for i in $(seq 10); do input tap {x} {y}; sleep 0.8; input keyevent BACK; sleep 0.8; done"
    values, _ = stage.records("keyboard", lambda: (phone.shell(act), stage.rest()))
    phone.tap(phone.find(f"Message {LONG}"))
    stage.rest(2)
    if not phone.is_keyboard_open():
        raise Failed("the keyboard doesn't open any more")
    open_field = phone.find(f"Message {LONG}")
    stage.picture("keyboard")
    if open_field[3] > field[1]:
        raise Failed("the message field stays behind the keyboard")
    # With the keyboard, the field is larger and comes a little closer to the chat.
    rows = stage.chat()
    now = open_field[1] - max(bottom for *_, bottom in rows)
    if not 0 <= now <= gap or not any(words == last for words, *_ in rows):
        raise Failed(f"the chat and the message field didn't move together: {gap} pixels between them before, and {now} now")
    phone.shell("input keyevent BACK")
    stage.rest(2)
    left = max(stage.chat(), key=lambda row: row[4])
    if left[0] != last:
        raise Failed("without the keyboard, the chat doesn't show the same as before")
    values["moved_px"] = abs(left[4] - bottom)
    return moved(values)


def memory(stage, given):
    stage.begins()
    stage.opens_chat()
    begin = stage.newest()
    stage.rest()
    stage.throws(up=True)
    stage.throws(up=False)
    said = stage.phone.shell(f"dumpsys meminfo {APP}")
    (stage.folder / "meminfo.txt").write_text(said + "\n")
    total = re.search(r"TOTAL(?: PSS)?:?\s+(\d+)", said)
    if not total:
        raise Failed("Android doesn't say how much memory the app has")
    # That the older pages really came: ten more throws have to lead far up.
    stage.throws(up=True)
    if stage.newest() > begin - 30:
        raise Failed("the chat didn't scroll")
    return {"memory_mb": int(total[1]) / 1024}


def rests(in_chat, stage, given):
    phone = stage.phone
    stage.begins()
    if in_chat:
        stage.opens_chat()
    before = stage.phone.nodes()
    # Whatever is made ahead of time is made by then, and so is what the look at the page has cost.
    stage.rest(15 if not given.quick else 3)
    pid = phone.pid()

    begin = work_of(phone, pid)
    values, _ = stage.records("rest", lambda: stage.rest(REST_S))
    end = work_of(phone, pid)
    if phone.pid() != pid:
        raise Failed("the app has started anew meanwhile")
    if [words for words, *_ in phone.nodes()] != [words for words, *_ in before]:
        values["changed"] = True
    return {**values, **worked(begin, end)}


def scenes():
    """Name and work of each scene, in the order in which they are played. The most important ones come first."""
    yield "start-with-profile", start
    yield "open", opens
    yield "scroll", scroll
    yield "dock", dock
    for name in REPLIES:
        yield f"reply-{name}", lambda stage, given, name=name: reply(name, stage, given)
    yield "reply-scrolled-up", reply_scrolled_up
    yield "memory", memory
    yield "keyboard", keyboard
    yield "rest-home", lambda stage, given: rests(False, stage, given)
    yield "rest-chat", lambda stage, given: rests(True, stage, given)
    yield "start-without-profile", start


# ---- Before and between the scenes ----


def check_phone(phone, given):
    is_simulated = phone.prop("ro.hardware") in ("ranchu", "goldfish")
    # Xiaomi has a switch of its own for each of these two, beside the usual one for debugging.
    refuses = 'the phone refuses {} over the cable. Developer options: switch on "USB debugging (Security settings)".'
    touched = subprocess.run(["adb", "-s", phone.serial, "shell", "input", "keyevent", "0"], capture_output=True, text=True, timeout=60)
    if "INJECT_EVENTS" in touched.stdout + touched.stderr:
        raise NoPhone(refuses.format("touches"))
    written = subprocess.run(["adb", "-s", phone.serial, "shell", "settings put global alfonso_measures 1 && settings delete global alfonso_measures"], capture_output=True, text=True, timeout=60)
    if "Exception" in written.stdout + written.stderr:
        raise NoPhone(refuses.format("settings"))
    phone.shell("input keyevent WAKEUP")
    if re.search(r"mDreamingLockscreen=true|isStatusBarKeyguard=true|KeyguardShowing=true", phone.shell("dumpsys window")):
        raise NoPhone("the phone is locked. Unlock it, and switch its screen lock off for the time of the measurements.")
    battery = re.search(r"level: (\d+)", phone.shell("dumpsys battery"))
    if not is_simulated and battery and int(battery[1]) < 50:
        raise NoPhone("the battery is below 50 percent. Many phones are slower then. Charge it first.")
    return {name: phone.prop(key) for name, key in {
        "maker": "ro.product.manufacturer", "model": "ro.product.model", "android": "ro.build.version.release", "api": "ro.build.version.sdk",
        "build": "ro.build.display.id", "patch": "ro.build.version.security_patch", "processor": "ro.soc.model",
    }.items()} | {"memory": phone.shell("cat /proc/meminfo").splitlines()[0], "simulated": is_simulated, "serial": phone.serial}


def install(phone, apk):
    """Puts the package on the phone, unless it's there already. Returns its SHA-256."""
    wanted = hashlib.sha256(apk.read_bytes()).hexdigest()
    there = phone.shell(f"pm path {APP}", check=False).removeprefix("package:").splitlines()
    if there and phone.shell(f"sha256sum {there[0]}", check=False).startswith(wanted):
        return wanted
    print("puts the package on the phone", flush=True)

    def installs():
        return subprocess.run(["adb", "-s", phone.serial, "install", "-r", str(apk)], capture_output=True, text=True, timeout=600)

    said = installs()
    if "UPDATE_INCOMPATIBLE" in said.stdout + said.stderr:
        # Each build machine has a debug key of its own. The app has nothing but invented data, so the old one can go.
        phone.adb("uninstall", APP)
        said = installs()
    if "Success" not in said.stdout:
        text = (said.stdout + said.stderr).strip()
        more = ""
        if "USER_RESTRICTED" in text:
            more = ' Developer options: switch on "Install via USB".'
        elif "NO_MATCHING_ABIS" in text:
            more = f" Build it for this phone: -Palfonso.processor={phone.prop('ro.product.cpu.abilist').split(',')[0]}"
        raise NoPhone(f"the package can't be installed: {text[-300:]}{more}")
    return wanted


# A file on the phone. `first` writes it once it has opened the long chat and chosen its level, and it says for which package and which level that was. So
# the app isn't measured without a kept chat when somebody has installed it anew meanwhile.
PREPARED = "/data/local/tmp/alfonso-measured"


def state_of(phone, about):
    """What has to stand in that file. Whoever installs the app anew gets one without a kept chat."""
    installed = re.search(r"firstInstallTime=(.*)", phone.shell(f"dumpsys package {APP}"))
    return hashlib.sha256(f"{about['package']} {about['level']} {installed[1].strip() if installed else ''}".encode()).hexdigest()


def with_profile(phone, wanted):
    """Has Android compile the app with its start profile, as after an installation from the store, or not at all."""
    phone.ends_app()
    if wanted:
        # The profile travels in the package. After an installation over the cable nobody but the app itself has it unpacked.
        phone.shell(f"am broadcast -a androidx.profileinstaller.action.INSTALL_PROFILE {PROFILES}")
        time.sleep(2)
        phone.ends_app()
        phone.shell(f"cmd package compile -f -m speed-profile {APP}", timeout=600)
    else:
        # Before Android 14 the shell may not take a compiled app back, but it may have it compiled anew with nothing but a check.
        if "Exception" in phone.shell(f"cmd package compile --reset {APP} 2>&1", check=False, timeout=600):
            phone.shell(f"cmd package compile -f -m verify {APP}", timeout=600)
    # Android's words for it are among those of all other apps.
    said = phone.shell("dumpsys package dexopt")
    its = said[said.find(f"[{APP}]"):].splitlines()[1:6]
    status = next((found[1] for found in (re.search(r"\[?status=([\w-]+)", line) for line in its) if found), "unknown")
    if (status == "speed-profile") != wanted:
        raise NoPhone(f"Android has compiled the app as \"{status}\", {'and not with its start profile' if wanted else 'although it was told not to'}")
    return status


def cool_down(phone):
    begin = time.monotonic()
    while phone.temperature() > COOL and time.monotonic() - begin < LONGEST_WAIT_S:
        time.sleep(20)


def read_all(out):
    """The finished runs of each scene."""
    found = {}
    for file in sorted(out.glob("*/*/run.json"), key=lambda file: (file.parent.parent.name, int(file.parent.name))):
        found.setdefault(file.parent.parent.name, []).append(json.loads(file.read_text()))
    return found


def play(phone, out, name, at, work, given):
    """One run. It gets a second try, and the report says so: a hint that lies over the page for a moment isn't the app's fault."""
    folder = out / name / str(at)
    if (folder / "run.json").exists():
        return json.loads((folder / "run.json").read_text())
    again = []
    for _ in range(2):
        # What a stopped run left is half a run.
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        run = {"celsius_before": phone.temperature()}
        try:
            run |= {"ok": True, "values": work(Stage(phone, folder), given)}
            break
        except Failed as error:
            again.append(str(error))
            run |= {"ok": False, "why": str(error)}
            print(f"    run {at}: {error}", flush=True)
            # Beside the folder of the run, which the next try empties.
            Stage(phone, folder.parent).picture(f"failed-{at}-{len(again)}")
    run |= {"celsius_after": phone.temperature(), "again": again}
    if run["ok"]:
        # Only a run that counts is finished. The others are played anew the next time.
        (folder / "run.json").write_text(json.dumps(run, indent=2) + "\n")
    return run


def measure(phone, given, out, about):
    failed = {}

    def tell():
        found = read_all(out)
        for name, runs in failed.items():
            found.setdefault(name, []).extend(runs)
        (out / "report.md").write_text(report(about, found, given.runs))

    def round_of(name, work, runs):
        folder = out / name
        if (given.only and not re.search(given.only, name)) or all((folder / str(at) / "run.json").exists() for at in range(1, runs + 1)):
            return
        if not about["simulated"]:
            cool_down(phone)
        print(f"{time.strftime('%H:%M')} {name}, {phone.temperature():.1f} °C", flush=True)
        failed[name] = [run for run in (play(phone, out, name, at, work, given) for at in range(1, runs + 1)) if not run["ok"]]
        tell()

    state = state_of(phone, about)
    if not (out / "first/1/run.json").exists() or phone.shell(f"cat {PREPARED}", check=False) != state:
        shutil.rmtree(out / "first", ignore_errors=True)
        print(f"{time.strftime('%H:%M')} first, {phone.temperature():.1f} °C", flush=True)
        with_profile(phone, True)
        run = play(phone, out, "first", 1, first, given)
        if not run["ok"]:
            raise NoPhone(f"the app doesn't get as far as its first chat: {run['why']}")
        phone.shell(f"echo {state} > {PREPARED}")
    for before, runs, scale in (("", given.runs, None), ("large-", 1, "2.0" if int(about["api"]) >= 34 else "1.3")):
        todo = [(before + name, work) for name, work in scenes()]
        if scale:
            phone.shell(f"settings put system font_scale {scale}")
        try:
            for wants_profile in (True, False):
                its = [(name, work) for name, work in todo if ("without-profile" in name) != wants_profile]
                its = [(name, work) for name, work in its if not all((out / name / str(at) / "run.json").exists() for at in range(1, runs + 1))]
                its = [(name, work) for name, work in its if not given.only or re.search(given.only, name)]
                if its:
                    with_profile(phone, wants_profile)
                    if not wants_profile:
                        # Without a compiled app, the start after that is another one than all later ones.
                        Stage(phone, out).begins()
                for name, work in its:
                    round_of(name, work, runs)
        finally:
            if scale:
                phone.shell("settings put system font_scale 1.0")
    tell()
    return {name: runs for name, runs in failed.items() if runs}


def commit():
    said = subprocess.run(["git", "-C", str(ROOT), "describe", "--always", "--dirty", "--abbrev=10", "--exclude=*"], capture_output=True, text=True)
    return said.stdout.strip() or "unknown"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out", type=Path, help="the folder for everything that comes of it")
    parser.add_argument("--apk", type=Path, help="the package, built with -Palfonso.measured=true")
    parser.add_argument("-s", "--serial", default=os.environ.get("ANDROID_SERIAL"), help="the phone, if there are several")
    parser.add_argument("--runs", type=int, default=RUNS, help=f"runs of each scene ({RUNS})")
    parser.add_argument("--level", default="everything", choices=("conversation", "activity", "work", "everything"),
                        help="how much of the Fonso's work the chat shows. The most is the default, because it's the heaviest")
    parser.add_argument("--only", help="only scenes whose name matches this expression")
    parser.add_argument("--quick", action="store_true", help="shorter pauses, only to see that the scenes work")
    parser.add_argument("--give-back", action="store_true", help="only give the phone its settings back, after the cable came off")
    given = parser.parse_args()

    signal.signal(signal.SIGTERM, lambda *_: sys.exit("stopped"))
    phones = [line.split()[0] for line in subprocess.run(["adb", "devices"], capture_output=True, text=True).stdout.splitlines()[1:] if "\tdevice" in line]
    if given.serial is None and len(phones) != 1:
        sys.exit(f"which phone? --serial, one of: {', '.join(phones) or 'none is connected'}")
    phone = Phone(given.serial or phones[0])
    keep = given.out / "settings-before.json"
    try:
        if given.give_back:
            return Settings(phone, keep).give_back()
        if given.apk is None or not given.apk.is_file():
            parser.error("--apk names no package. README.md says how it's built, under \"How fast it is\"")
        about = check_phone(phone, given)
        given.out.mkdir(parents=True, exist_ok=True)
        about["package"] = install(phone, given.apk)
        version = re.search(r"versionName=(\S+)", phone.shell(f"dumpsys package {APP}"))
        about |= {"version": version[1] if version else "unknown", "level": given.level.capitalize(), "commit": commit()}
        known = given.out / "phone.json"
        if known.exists():
            before = json.loads(known.read_text())
            other = [name for name in ("model", "serial", "build", "package", "level") if before[name] != about[name]]
            if other:
                sys.exit(f"{given.out} holds the numbers of another {' and '.join(other)}. Take a new folder.")
        known.write_text(json.dumps(about, indent=2) + "\n")
        with Settings(phone, keep):
            missing = measure(phone, given, given.out, about)
            phone.shell("input keyevent HOME", check=False)
    except (NoPhone, Failed) as error:
        sys.exit(f"{error}")
    except KeyboardInterrupt:
        sys.exit("\nstopped. The same command goes on from here.")
    print(f"the report: {given.out / 'report.md'}")
    if missing:
        sys.exit("not measured: " + ", ".join(f"{name} ({runs[-1]['why']})" for name, runs in missing.items()) + ". The same command tries them again.")


if __name__ == "__main__":
    main()
