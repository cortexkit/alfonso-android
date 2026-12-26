#!/usr/bin/env python3
"""Tries alerts on a phone, also with a dead app, which no test inside of the app can do.

    ./gradlew :push:assembleDebugAndroidTest -Palfonso.hooks=true -Palfonso.processor=arm64-v8a
    ANDROID_SERIAL=... scripts/alerts-on-phone.py target/gradle/push/outputs/apk/androidTest/debug/push-debug-androidTest.apk

It wants a simulated phone with Google's services but without its store ("google_apis" and not "google_apis_playstore"): only there adb can be
root, and Android lets nobody else send a message in Google's place. It takes a small app of its own and deletes that one's data. For a
moment the phone has the PIN 1234.

  1. Android's question about notifications, from Android 13 on.
  2. AlertsOnPhoneTest: what a notification says and carries, taps, a hundred at once, a locked screen.
  3. The app is dead, and a sealed message comes. The notification has its words, no core was opened for it, and a tap opens the page.
  4. The same with a message that can't be opened. The fixed text shows, and a tap opens the bell, the list of all
     that waits.

No time that it prints says anything about a real phone, unless it runs on one.
"""
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = "io.cortexkit.alfonso.push.test"
SAMPLES = ROOT / "rust/phone-alerts/fixtures/push-fcm-v1.1/reader.json"
TOO_LONG = 60
# Every core notes how it finds its cache.
A_CORE = "Cache("


def adb(*args, check=True):
    done = subprocess.run(["adb", *args], capture_output=True, text=True, errors="replace")
    if check and done.returncode:
        sys.exit(f"adb {' '.join(args)}: {done.stderr or done.stdout}")
    return done.stdout + done.stderr


def shell(command, check=True):
    return adb("shell", command, check=check)


def pid():
    return shell(f"pidof {APP}", check=False).strip()


def log():
    return adb("logcat", "-d", "-v", "tag", "-s", "alfonso-alerts", "alfonso-alerts-test", "alfonso-core", "AndroidRuntime")


def fail(what):
    sys.exit(f"{log()}\nFAILED: {what}")


def until(what, done):
    end = time.monotonic() + TOO_LONG
    while not done():
        if time.monotonic() > end:
            fail(f"never happened: {what}")
        time.sleep(0.2)


def check(what, good):
    if not good:
        fail(what)
    print(f"  ok: {what}", flush=True)


def run_tests(name, *more, may_skip=False):
    out = shell(f"am instrument -w -r {' '.join(more)} -e class io.cortexkit.alfonso.push.{name} {APP}/androidx.test.runner.AndroidJUnitRunner")
    ended = re.findall(r"INSTRUMENTATION_STATUS_CODE: (-?\d+)", out)
    good, skipped = ended.count("0"), ended.count("-4") + ended.count("-3")
    # Its words name the reason, for example a build without the hooks.
    if "OK (" not in out or not good + skipped or skipped and not may_skip:
        fail(out)
    print(f"  ok: {name}, {good} passed, {skipped} skipped", flush=True)


def place_of(words):
    shell("uiautomator dump /sdcard/alerts-test.xml", check=False)
    screen = shell("cat /sdcard/alerts-test.xml", check=False)
    found = re.search(rf'text="[^"]*{re.escape(words)}[^"]*"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', screen)
    if not found:
        return None
    left, top, right, bottom = map(int, found.groups())
    return (left + right) // 2, (top + bottom) // 2


def tap(words):
    shell("cmd statusbar expand-notifications")
    places = [None, None]

    def rests():
        places.append(place_of(words))
        return places[-1] is not None and places[-1] == places[-2]

    until(f'"{words}" in the list of notifications', rests)
    shell("input tap {} {}".format(*places[-1]))


def comes_to_a_dead_app(case, words, page):
    shell("input keyevent KEYCODE_HOME")
    shell(f"am kill {APP}")
    until("the app is dead", lambda: not pid())
    adb("logcat", "-c", check=False)
    message = next(each for each in json.loads(SAMPLES.read_text())["cases"] if each["name"] == case)["messages"][0]["data"]
    fields = " ".join(f"--es '{name}' '{value}'" for name, value in message.items())
    # With the flags of Google's services for an urgent message, and one for an app that no person has opened yet.
    out = shell("am broadcast -f 0x10000020 -a com.google.android.c2dm.intent.RECEIVE "
                f"-n {APP}/com.google.firebase.iid.FirebaseInstanceIdReceiver {fields}")
    if "Broadcast completed" not in out:
        fail(out)
    until("the notification", lambda: f"tag={message['id']}" in shell("dumpsys notification --noredact"))
    until("it's remembered", lambda: "remembered" in log())
    lines = log()
    check("no core was opened for it", A_CORE not in lines)
    check("no word of it is in the record", words not in lines and message["id"] not in lines)
    print("  " + next(line for line in lines.splitlines() if "in milliseconds" in line))
    shell(f"am kill {APP}")
    until("the app is dead again", lambda: not pid())
    tap(words)
    until("the page", lambda: f"opened {page}" in log())
    # Otherwise the look above would have found nothing in any case.
    until("the page has opened a core", lambda: A_CORE in log())
    time.sleep(2)
    check(f"a tap has opened {page} once", log().count("opened ") == 1)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    print(f"Android {shell('getprop ro.build.version.release').strip()}, {shell('getprop ro.product.model').strip()}")
    said = adb("root", check=False)
    adb("wait-for-device")
    if shell("id -u").strip() != "0":
        sys.exit(f"adb can't be root here: {said.strip()}. It needs a simulated phone with a \"google_apis\" system")
    adb("uninstall", APP, check=False)
    adb("install", "-t", sys.argv[1])

    print("1. the permission")
    run_tests("PermissionOnPhoneTest", may_skip=int(shell("getprop ro.build.version.sdk")) < 33)
    print("2. notifications and taps")
    run_tests("AlertsOnPhoneTest")
    print("3. a message for a dead app")
    run_tests("DeadAppPreparation", "-e dead yes")
    comes_to_a_dead_app("alert", "Approve a settings change", "Approval")
    print("4. one that can't be opened")
    comes_to_a_dead_app("alert_that_does_not_open", "A decision needs you", "Bell")
    print("PASSED")


if __name__ == "__main__":
    main()
