#!/usr/bin/env python3
"""What scripts/measure-app.py works out, with frames that are made up, and how it treats the phone, without one."""
import contextlib
import io
import json
import signal
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from support import script

measure = script("measure-app")

MS = 1_000_000
# 60 pictures in a second.
FRAME = 16_666_667


def log(*frames, lost=0, rate=60.0):
    """A file as the app writes it. A frame is how many places after the first one it was asked for, how long it took, and what it was given."""
    lines = [f"# display_rate={rate}", f"# lost={lost}", "intended_vsync_ns,total_ns,deadline_ns"]
    return measure.Frames("\n".join(lines + [f"{1000 * MS + round(at * FRAME)},{round(took * MS)},{round(given * MS)}" for at, took, given in frames]) + "\n")


def smooth(count, but=()):
    """So many frames in time, one after the other. `but` has the length of those that take longer, by their place."""
    return log(*((at, dict(but).get(at, 8), 16) for at in range(count)))


class WhatFramesSay(unittest.TestCase):
    def test_frames_in_time(self):
        frames = smooth(100)
        self.assertEqual((frames.late_count(), frames.late_pairs(), frames.in_time_percent()), (0, 0, 100))
        self.assertAlmostEqual(frames.longest_gap_ms(), 16.67, 2)

    def test_a_planted_late_frame(self):
        frames = smooth(200, {50: 20})
        self.assertEqual((frames.late_count(), frames.late_pairs(), frames.in_time_percent()), (1, 0, 99.5))
        # From the end of the frame before, which came 8 ms after its beginning, to the end of the late one.
        self.assertAlmostEqual(frames.longest_gap_ms(), 16.67 - 8 + 20, 2)

    def test_late_frames_in_a_row(self):
        self.assertEqual(smooth(50, {10: 20, 11: 20}).late_pairs(), 1)
        self.assertEqual(smooth(50, {10: 20, 11: 20, 12: 20}).late_pairs(), 2, "three in a row count twice")
        self.assertEqual(smooth(50, {10: 20, 12: 20}).late_pairs(), 0)

    def test_a_frame_has_as_much_time_as_android_gives_it(self):
        self.assertEqual(log((0, 20, 24), (1, 20, 16)).late(), [False, True])
        # Android 10 and 11 don't say it.
        self.assertEqual(log((0, 16, 0), (1, 17, 0)).late(), [False, True])
        self.assertEqual(log((0, 9, 0), rate=120.0).late(), [True])

    def test_a_rest_is_no_gap_and_a_long_frame_is_one(self):
        self.assertEqual(log((0, 8, 16), (600, 9, 16)).longest_gap_ms(), 9)
        self.assertEqual(log((0, 8, 16), (600, 70, 16)).longest_gap_ms(), 70)
        # The frames that fell into a long one are missing, and the next one follows it.
        self.assertAlmostEqual(log((0, 8, 16), (1, 60, 16), (4, 20, 16)).longest_gap_ms(), 68.67, 2)

    def test_no_frame_at_all(self):
        values = log().values()
        self.assertEqual((values["frames"], values["late"], values["in_time"], values["gap_ms"]), (0, 0, 100, 0))

    def test_a_recording_in_two_parts(self):
        both = measure.together([smooth(100, {5: 20}).values(), smooth(300, {5: 40, 6: 40}).values()])
        self.assertEqual((both["frames"], both["late"], both["pairs"], both["in_time"]), (400, 3, 1, 99.25))
        self.assertGreater(both["gap_ms"], 45)

    def test_lost_frames_are_known(self):
        self.assertTrue(log((0, 8, 16)).is_whole)
        self.assertFalse(log((0, 8, 16), lost=2).is_whole)
        self.assertFalse(measure.Frames("1,2,3\n").is_whole, "a file that says nothing about it")


ABOUT = {
    "maker": "Some", "model": "Phone", "processor": "T1", "memory": "MemTotal: 3000000 kB", "android": "15", "api": "35", "build": "b", "patch": "p",
    "version": "0.1.0", "package": "0" * 64, "commit": "abc", "level": "Everything", "simulated": False,
}


def runs(values, **more):
    return [{"ok": True, "values": {**smooth(200).values(), **value}, "celsius_before": 30.0, "celsius_after": 31.5, **more} for value in values]


class TheReport(unittest.TestCase):
    def line(self, what, scenes, **about):
        page = measure.report({**ABOUT, **about}, scenes, 5)
        found = [line for line in page.splitlines() if line.startswith(f"| {what} |")]
        self.assertEqual(len(found), 2, "one for the usual letters and one for the largest")
        return [cell.strip() for cell in found[0].strip("|").split("|")]

    def test_the_worst_of_five_counts(self):
        start = "Start until the last known home page shows, with the start profile"
        good = {"start-with-profile": runs([{"home_ms": ms} for ms in (900, 1000, 1500, 950, 990)])}
        self.assertEqual(self.line(start, good)[2:], ["900 ms, 1000 ms, 1500 ms, 950 ms, 990 ms", "1500 ms", "passed"])
        bad = {"start-with-profile": runs([{"home_ms": ms} for ms in (900, 1000, 1501, 950, 990)])}
        self.assertEqual(self.line(start, bad)[3:], ["1501 ms", "**missed**"])

    def test_the_worst_share_of_frames_is_the_smallest(self):
        scroll = {"scroll": runs([{"in_time": share} for share in (99.5, 98.9, 100, 100, 100)])}
        self.assertEqual(self.line("Scrolling the chat: frames in time", scroll)[3:], ["98.90 %", "**missed**"])

    def test_one_late_frame_during_a_reply_is_too_many(self):
        for but, verdict in (({}, "passed"), ({30: 25}, "**missed**")):
            values = [smooth(100).values()] * 4 + [smooth(100, but).values()]
            self.assertEqual(self.line("Reply `long`: late frames", {"reply-long": runs(values)})[4], verdict)

    def test_what_was_not_measured_says_so(self):
        what = "Memory with home and one long chat open, after the long scroll"
        self.assertEqual(self.line(what, {})[2:], ["–", "–", "not measured"])
        failed = {"memory": [{"ok": False, "why": "the chat didn't scroll"}]}
        self.assertEqual(self.line(what, failed)[4], "not measured: the chat didn't scroll")
        few = {"memory": runs([{"memory_mb": 150}] * 4)}
        self.assertEqual(self.line(what, few)[4], "not measured: only 4 of 5 runs")
        few["memory"][0]["values"]["memory_mb"] = 201
        self.assertEqual(self.line(what, few)[4], "**missed**", "one run is enough to miss it")

    def test_lost_frames_never_pass(self):
        lost = {"dock": runs([{"whole": False}] + [{}] * 4)}
        self.assertEqual(self.line("Scrubbing the dock: longest gap", lost)[4], "not measured: Android lost frames")

    def test_every_number_of_a_simulated_phone_means_nothing(self):
        scenes = {name: runs([{"home_ms": 1, "from_lift_ms": 1, "from_touch_ms": 1, "block_ms": 1, "memory_mb": 1, "worked_ms": 1, "world_ms": 1, "moved_px": 1}] * 5) for name, _ in measure.scenes()}
        scenes |= {f"large-{name}": its[:1] for name, its in scenes.items()}
        page = measure.report({**ABOUT, "simulated": True}, scenes, 5)
        lines = [line for line in page.splitlines() if line.startswith("| ") and not line.startswith("| What")]
        self.assertEqual(len(lines), 2 * len(measure.limits()))
        for line in lines:
            self.assertTrue(line.endswith("| a simulated phone, means nothing |"), line)
        self.assertNotIn("passed", page)

    def test_every_scene_has_a_limit_and_every_limit_a_scene(self):
        self.assertEqual({name for name, _ in measure.scenes()}, {limit.scene for limit in measure.limits()})

    def test_the_phone_is_named(self):
        page = measure.report(ABOUT, {"memory": runs([{"memory_mb": 1}], again=["a hint lay over it"])}, 5)
        for words in ("Some Phone", "Android 15", "30.0 to 31.5 °C", "commit abc", "memory, run 1: a hint lay over it"):
            self.assertIn(words, page)
        self.assertNotIn("The display ran at", page)
        self.assertIn("**The display ran at 120", measure.report(ABOUT, {"dock": runs([{"display_rate": 120.0}])}, 5))


class WhatThePhoneSays(unittest.TestCase):
    def test_the_work_of_a_thread(self):
        stat = "4711 (a name (with) 7 8) S 1 2 3 4 5 6 7 8 9 10 120 30 0 0 20 0 1 0 5"
        self.assertEqual(measure.ticks_of(stat), 150)

    def test_the_work_of_an_app_at_rest(self):
        def look(ticks, **threads):
            lines = [f"/proc/9/task/{number} {ns} 77 3 {name}" for number, (name, ns) in enumerate(threads.items(), 9)]
            return measure.work_in("\n".join([f"9 (some app) S 1 2 3 4 5 6 7 8 9 10 {ticks} 0 0 0 20", *lines]))

        begin = look(80, main=500 * MS)
        self.assertEqual(measure.worked(begin, look(80, main=503 * MS)), {"worked_ms": 3, "world_ms": 0}, "too little for a tick")
        self.assertEqual(measure.worked(begin, look(90, main=501 * MS)), {"worked_ms": 100, "world_ms": 0}, "a thread has ended meanwhile")
        end = measure.work_in("9 (a) S 1 2 3 4 5 6 7 8 9 10 80 0 0 0 20\n/proc/9/task/9 500000000 1 1 main\n/proc/9/task/12 4000000 1 1 demo-world")
        self.assertEqual(measure.worked(begin, end), {"worked_ms": 4, "world_ms": 4})

    def test_the_things_of_a_page(self):
        def node(words, bounds, app=measure.APP):
            return f'<node text="{words}" content-desc="" package="{app}" bounds="{bounds}" />'

        page = "<hierarchy>" + node("There", "[0,10][100,50]") + node("Without a height", "[0,10][100,10]") + node("Of another app", "[0,0][9,9]", "some.app") + "</hierarchy>"
        self.assertEqual(measure.nodes_in(page), [("There", 0, 10, 100, 50)])

    def test_the_message_of_a_text(self):
        self.assertEqual(measure.message_of("Which way is it (10999000)?"), 9990)
        self.assertEqual(measure.message_of("Close the gate (101000104)."), 10_001)
        self.assertIsNone(measure.message_of("Gate (2)"))
        self.assertEqual(measure.message_of("    pace = 72  # 10999042"), 9990)
        self.assertEqual(measure.message_of("just about 10999042"), 9990)
        for text in ("photo-0000000000000000417.jpeg", "2031-05-17", "`harbour_2031_05_17`", "4f1c9a7be02d5588d1e3a6470bc92f1e7a45"):
            self.assertIsNone(measure.message_of(text), text)


class APhone:
    """Remembers its settings, and can lose its cable."""

    def __init__(self, **settings):
        self.settings, self.is_there, self.said = settings, True, []

    def shell(self, command, **_):
        if not self.is_there:
            raise measure.NoPhone("device offline")
        self.said.append(command)
        words = command.split()
        if words[:2] == ["settings", "get"]:
            return self.settings.get(" ".join(words[2:4]), "null")
        if words[:2] == ["settings", "put"]:
            self.settings[" ".join(words[2:4])] = words[4]
        if words[:2] == ["settings", "delete"]:
            self.settings.pop(" ".join(words[2:4]), None)
        return ""


class TheSettings(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.keep = Path(folder.name) / "settings-before.json"
        self.before = {"system font_scale": "1.15", "global animator_duration_scale": "0", "global zen_mode": "1"}

    def test_they_come_back_after_every_end(self):
        for end in (None, KeyboardInterrupt, SystemExit, measure.Failed):
            phone = APhone(**self.before)
            with contextlib.suppress(KeyboardInterrupt, SystemExit, measure.Failed), measure.Settings(phone, self.keep):
                self.assertEqual(phone.settings["system font_scale"], "1.0")
                if end:
                    raise end
            self.assertEqual(phone.settings, self.before, end)
            self.assertIn("cmd notification set_dnd priority", phone.said)
            self.assertFalse(self.keep.exists())
        self.assertIs(signal.getsignal(signal.SIGINT), signal.default_int_handler)

    def test_a_run_that_was_killed_does_not_make_its_own_settings_the_phones(self):
        phone = APhone(**self.before)
        measure.Settings(phone, self.keep).__enter__()
        with measure.Settings(phone, self.keep):
            pass
        self.assertEqual(phone.settings, self.before)

    def test_a_phone_without_its_cable_gets_them_later(self):
        phone = APhone(**self.before)
        with contextlib.redirect_stderr(io.StringIO()) as said:
            with measure.Settings(phone, self.keep):
                phone.is_there = False
        self.assertIn("--give-back", said.getvalue())
        phone.is_there = True
        measure.Settings(phone, self.keep).give_back()
        self.assertEqual(phone.settings, self.before)


class GoingOn(unittest.TestCase):
    def test_what_is_finished_is_not_played_again(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(measure, "Stage"), contextlib.redirect_stdout(io.StringIO()):
            out, phone, tries = Path(folder), mock.Mock(), []
            phone.temperature.return_value = 25.0

            def work(stage, given):
                tries.append(1)
                if len(tries) in (1, 4, 5):
                    raise measure.Failed("no message of the chat is on the page")
                return smooth(10).values()

            run = measure.play(phone, out, "scroll", 1, work, None)
            self.assertEqual((run["ok"], run["again"], len(tries)), (True, ["no message of the chat is on the page"], 2))
            measure.play(phone, out, "scroll", 1, work, None)
            self.assertEqual(len(tries), 2)
            self.assertTrue(measure.play(phone, out, "scroll", 2, work, None)["ok"])
            self.assertFalse(measure.play(phone, out, "scroll", 10, work, None)["ok"], "two tries, and no third one")
            (out / "scroll/2/run.json").rename(out / "scroll/10/run.json")
            self.assertEqual([len(its) for its in measure.read_all(out).values()], [2])
            self.assertEqual(json.loads((out / "scroll/1/run.json").read_text())["again"], run["again"])


if __name__ == "__main__":
    unittest.main()
