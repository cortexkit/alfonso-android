#!/usr/bin/env python3
"""Lets the core of the debug app panic and hang, and looks from outside at what becomes of the app.

    ./gradlew :app:assembleDebug -Palfonso.hooks=true -Palfonso.processor=arm64-v8a
    ANDROID_SERIAL=... scripts/hang-test.py target/gradle/app/outputs/apk/debug/app-debug.apk [--pictures DIR]

It installs the app and deletes its data. A test inside the app can't do this, because it would end together with the
process. It takes about six minutes, because the times are the real ones: a hang counts after 40 seconds.

  1. A panic: the same process, the same screen, another core.
  2. A hang: the process ends, and Android makes the screen again without anybody starting it. What was typed and tapped
     during the hang is there.
  3. A second hang within ten minutes: the same process stays and offers "Restart". The core wakes up, and the offer goes.
  4. A third hang: a tap on "Restart" brings the app back.
  5. Android freezes the app in the back for longer than a hang takes. At the return nothing is restarted.

No time that it prints says anything about a real phone, unless it runs on one.
"""
import argparse
import pathlib
import re
import subprocess
import sys
import time

APP = "io.cortexkit.alfonso.debug"
# The icon that is on from the beginning. The screen behind it can't be started from outside.
SCREEN = f"{APP}/io.cortexkit.alfonso.icon.butter"
RECEIVER = f"{APP}/io.cortexkit.alfonso.PlantReceiver"
TOO_LONG = 180


def adb(*args, check=True):
    done = subprocess.run(["adb", *args], capture_output=True, text=True, errors="replace")
    if check and done.returncode:
        sys.exit(f"adb {' '.join(args)}: {done.stderr or done.stdout}")
    return done.stdout


def shell(command, check=True):
    return adb("shell", command, check=check)


def do(what, text=""):
    out = shell(f"am broadcast -n {RECEIVER} --es do {what} --es text '{text}'")
    if "result=0" not in out:
        sys.exit(out)


def pid():
    out = shell(f"pidof {APP}", check=False).split()
    return int(out[0]) if out else None


def log(process=None):
    """The lines of the app: the time, the process, the text."""
    lines = []
    for line in adb("logcat", "-d", "-v", "epoch", "-s", "alfonso-core", "alfonso-demo").splitlines():
        found = re.match(r"\s*(\d+\.\d+)\s+(\d+)\s+\d+ \w (alfonso-\w+)\s*: (.*)", line)
        if found and process in (None, int(found.group(2))):
            lines.append((float(found.group(1)), int(found.group(2)), found.group(4)))
    return lines


def shown():
    """What the screen of the present process shows, as it said last: the core, the number of Fonsos, the chosen one."""
    for _, _, text in reversed(log(pid())):
        found = re.match(r"shown (.*), core (\d+), (\d+) Fonsos, chosen (.*)", text)
        if found:
            return found.group(1), int(found.group(2)), int(found.group(3)), found.group(4)
    return None, 0, 0, None


def tell():
    """Asks the app what the last process has left, and whether it offers to restart."""
    tell.count += 1
    mark = f"asked {tell.count}"
    do("tell", mark)
    until("the app tells", lambda: any(text.startswith(f"{mark}:") for _, _, text in log(pid())))
    line = next(text for _, _, text in log(pid()) if text.startswith(f"{mark}:"))
    before, offers = re.match(r".*: before (.*), offers restart: (\w+)", line).groups()
    return before, offers == "true"


tell.count = 0


def fail(what):
    for line in log()[-40:]:
        print("   ", *line)
    sys.exit(f"FAILED: {what}")


def until(what, done):
    end = time.monotonic() + TOO_LONG
    while not done():
        if time.monotonic() > end:
            fail(f"never happened: {what}")
        time.sleep(0.5)


def check(what, actual, expected):
    if actual != expected:
        fail(f"{what}: {actual!r} instead of {expected!r}")
    print(f"  ok: {what}: {actual!r}", flush=True)


def in_front():
    """The app whose screen is in front. Not which screen: Android can name it by the icon or by what lies behind it."""
    found = re.search(r"(?:topResumedActivity|mResumedActivity|ResumedActivity)[=:].*?ActivityRecord\{\S+ \S+ (\S+)", shell("dumpsys activity activities"))
    return found.group(1).split("/")[0] if found else None


def button(text):
    """Where a button is, if it's there."""
    shell("uiautomator dump /sdcard/hang-test.xml", check=False)
    found = re.search(rf'text="{text}"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', shell("cat /sdcard/hang-test.xml", check=False), re.I)
    if not found:
        return None
    left, top, right, bottom = map(int, found.groups())
    return (left + right) // 2, (top + bottom) // 2


def picture(folder, name):
    if folder:
        folder.mkdir(parents=True, exist_ok=True)
        (folder / f"{name}.png").write_bytes(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True).stdout)


def comes_back(old):
    until("the process ends", lambda: pid() != old)
    until("the app comes back", lambda: pid() not in (None, old))
    until("the Fonsos are there again", lambda: shown()[2] == 20)
    ended = [at for at, process, text in log() if process == old][-1]
    again = next(at for at, process, text in log(pid()) if ", 20 Fonsos" in text)
    print(f"  from the last word of the old process to the Fonsos: {again - ended:.2f} s")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("apk")
    parser.add_argument("--pictures", type=pathlib.Path)
    asked = parser.parse_args()
    print(f"Android {shell('getprop ro.build.version.release').strip()}, {shell('getprop ro.product.model').strip()}")
    adb("install", "-r", asked.apk)
    shell(f"am force-stop {APP}; pm clear {APP}")
    adb("logcat", "-c", check=False)
    out = shell(f"am start -n {SCREEN}")
    if "Error" in out:
        sys.exit(out)
    until("the Fonsos", lambda: shown()[2] == 20)
    picture(asked.pictures, "1-start")

    print("1. a panic")
    old, core = pid(), shown()[1]
    do("panic")
    do("choose", "Moss")
    until("the next core", lambda: shown()[1] == core + 1)
    until("the tap from meanwhile is done", lambda: shown()[3] == "Moss")
    check("the process is the same", pid() == old, True)
    check("in front", in_front(), APP)

    print("2. a hang")
    do("hang")
    do("type", "typed while it hung")
    do("choose", "Lark")
    time.sleep(5)
    check("nobody has chosen Lark yet", shown()[3], "Moss")
    comes_back(old)
    until("the tap from the hang is done", lambda: shown()[3] == "Lark")
    check("the words from the hang", tell()[0], "[typed while it hung]")
    check("in front, and nobody has started it", in_front(), APP)
    picture(asked.pictures, "2-after-the-hang")

    print("3. a second hang within ten minutes")
    old = pid()
    do("hang")
    do("choose", "Rook")
    until("the app offers to restart", lambda: tell()[1])
    check("the process is the same", pid(), old)
    check("the button is on the screen", button("Restart") is not None, True)
    picture(asked.pictures, "3-restart")
    do("work")
    until("the offer is gone", lambda: not tell()[1])
    until("the tap from the hang is done", lambda: shown()[3] == "Rook")
    check("the process is the same", pid(), old)

    print("4. the person taps \"Restart\"")
    do("hang")
    do("choose", "Wren")
    until("the app offers to restart", lambda: tell()[1])
    until("the button is there", lambda: button("Restart"))
    shell("input tap {} {}".format(*button("Restart")))
    comes_back(old)
    until("the tap from the hang is done", lambda: shown()[3] == "Wren")
    check("in front", in_front(), APP)

    print("5. frozen in the back")
    old, core = pid(), shown()[1]
    shell("input keyevent KEYCODE_HOME")
    until("the note is written", lambda: "note" in shell(f"run-as {APP} ls no_backup/core", check=False).split())
    frozen = shell(f"am freeze {APP}", check=False)
    print(f"  am freeze: {frozen.strip() or 'done'}")
    time.sleep(75)
    shell(f"am unfreeze {APP}", check=False)
    shell(f"am start -n {SCREEN}")
    time.sleep(10)
    check("the process is the same", pid(), old)
    check("the core is the same", shown()[1], core)
    check("nothing is offered", tell()[1], False)
    until("the note is gone", lambda: "note" not in shell(f"run-as {APP} ls no_backup/core", check=False).split())
    print("PASSED")


if __name__ == "__main__":
    main()
