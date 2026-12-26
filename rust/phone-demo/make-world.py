#!/usr/bin/env python3
"""Writes the folder world/: the replies of three invented computers, and the index that says when which one holds.

    rust/phone-demo/make-world.py

The players read only the folder, never this script. It exists because a change at one computer is one fact here and three
files there: the notice, the list as a new reading brings it, and what a watch says that is opened after it. Small things
may just as well be changed in the folder by hand.

Every reply begins as a copy of one that the services themselves have recorded (rust/phone-wire/fixtures), and only
names, words, moments and numbers are put into it. So a member that nobody here thinks of is there all the same.
"""
import copy
import hashlib
import itertools
import json
import shutil
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORLD = HERE / "world"
SAMPLES = HERE.parent / "phone-wire/fixtures"
QUESTIONS = HERE.parent / "phone-question/fixtures"
BOARDS = HERE.parent / "phone-board/fixtures"


def shared_samples(crate):
    """Those of a crate from the repository of the shared rules. Only Cargo knows where it has put it."""
    folder = subprocess.check_output([HERE.parent.parent / "scripts/crate-folder.sh", crate], text=True)
    return Path(folder.strip()) / "fixtures"


APPROVALS = shared_samples("phone-approval")
POSTS = shared_samples("chat-outbox")

SECOND = 1_000
MINUTE = 60 * SECOND
HOUR = 60 * MINUTE

# Half past nine in the morning in most of Europe, on a Monday in spring.
STARTS_AT = 1_806_305_400_000


# A player fills in how often something has changed at the computer. See the readme of the folder.
COUNT = "@count"


def sample(name, folder=SAMPLES):
    return json.loads((folder / name).read_text())


def digest(*words):
    return hashlib.sha256("/".join(map(str, words)).encode()).hexdigest()


COMPUTERS = [("workshop", "Workshop"), ("studio", "Studio"), ("attic", "Attic")]

# Name, computer, word beside the name, project
FONSOS = [
    ("Quill", "workshop", "", "Tide tables"),
    ("Ember", "workshop", "", "Tide tables"),
    ("Moss", "workshop", "docs", "Orchard"),
    ("Juniper", "workshop", "", "Orchard"),
    ("Pebble", "workshop", "", "Lighthouse"),
    ("Tansy", "workshop", "", "Lighthouse"),
    ("Marlow", "workshop", "tests", "Lighthouse"),
    ("Rook", "studio", "", "Star atlas"),
    ("Saffron", "studio", "", "Star atlas"),
    ("Bramble", "studio", "", "Recipe box"),
    ("Clover", "studio", "", "Recipe box"),
    ("Hazel", "studio", "", "Recipe box"),
    ("Flint", "studio", "", "Weather station"),
    ("Thistle", "studio", "", "Weather station"),
    ("Wren", "attic", "", "Night train"),
    ("Sorrel", "attic", "", "Night train"),
    ("Birch", "attic", "", "Night train"),
    ("Fennel", "attic", "", "Paper boats"),
    ("Lark", "attic", "", "Paper boats"),
    # A long name and words from right to left have to fit, too.
    ("Otter of the Seven Rivers", "attic", "", "Paper boats"),
]

# The pictures that a person can pick, each with the newest version that it's drawn in. The Fonsos get them in turn.
PICTURES = [
    ("creature.wild", 5),
    ("creature.wild-plus", 3),
    ("creature.sprouts", 3),
    ("creature.pixel-critters", 3),
    ("creature.knitted-toys", 3),
    ("creature.small-robots", 3),
    ("creature.drawn-heads", 3),
]
GENOME_BYTES = 16_384

# What stands on the boards, for each lane its steps from the first to the last.
LANES = {
    "North harbour": ["Measure the pier", "Compare with last year", "Correct the springs", "Print the table"],
    "South harbour": ["Take the soundings", "Mark the sandbank", "Correct the neaps", "Print the table"],
    "Flood marks": ["Find all marks on the wall", "Read the old forecasts", "Compare both", "Draw the new line", "Tell the harbour"],
    "Grafting guide": ["Choose the branches", "The first graft", "The second graft", "The third graft", "Name the trees"],
    "Winter sky": [
        "Orion", "Taurus", "Gemini", "Auriga", "Canis Major", "Canis Minor", "Lepus", "Monoceros", "Eridanus", "Perseus",
        "Cassiopeia", "Cepheus", "Lynx", "Cancer", "Columba", "Puppis", "Fornax", "Triangulum", "Aries", "Camelopardalis",
    ],
    "Names of the stars": ["Sirius", "Rigel", "Capella", "Aldebaran", "Castor"],
    "Routes": [
        "Over the hill", "Through the wood", "Past the mill", "Along the canal", "By the old road", "Along the river", "Over the bridge",
        "Compare the times", "Ask the ferry", "Draw the map", "Write the timetable",
    ],
    "New lamp": ["Clean the lens", "Turn the lamp on", "Measure at night", "Write it down"],
}


# ---- The fingerprint of a picture: BLAKE3, which Python doesn't have ----

IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
ORDER = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8
MASK = 0xFFFFFFFF


def compress(chaining, block, counter, length, flags):
    words = [int.from_bytes(block[at:at + 4], "little") for at in range(0, 64, 4)]
    state = [*chaining, *IV[:4], counter & MASK, counter >> 32, length, flags]

    def mix(a, b, c, d, x, y):
        for more, first, second in ((x, 16, 12), (y, 8, 7)):
            state[a] = (state[a] + state[b] + more) & MASK
            state[d] ^= state[a]
            state[d] = (state[d] >> first | state[d] << (32 - first)) & MASK
            state[c] = (state[c] + state[d]) & MASK
            state[b] ^= state[c]
            state[b] = (state[b] >> second | state[b] << (32 - second)) & MASK

    for _ in range(7):
        for at in range(4):
            mix(at, at + 4, at + 8, at + 12, words[2 * at], words[2 * at + 1])
        for at in range(4):
            mix(at, (at + 1) % 4 + 4, (at + 2) % 4 + 8, (at + 3) % 4 + 12, words[8 + 2 * at], words[9 + 2 * at])
        words = [words[at] for at in ORDER]
    return tuple(state[at] ^ state[at + 8] for at in range(8))


def blake3(data):
    """The 32 bytes of BLAKE3, as hexadecimal digits."""

    def chunk(at, end, top):
        chaining, blocks = IV, max(1, -(-(end - at) // 64))
        for number in range(blocks):
            block = data[at + 64 * number:min(end, at + 64 * number + 64)]
            flags = (CHUNK_START if number == 0 else 0) | (CHUNK_END | top if number == blocks - 1 else 0)
            chaining = compress(chaining, block.ljust(64, b"\0"), at // 1024, len(block), flags)
        return chaining

    def tree(at, end, top):
        chunks = -(-(end - at) // 1024)
        if chunks <= 1:
            return chunk(at, end, top)
        # The left side is the largest full tree that leaves something for the right one.
        middle = at + 1024 * (1 << (chunks - 1).bit_length() - 1)
        both = b"".join(word.to_bytes(4, "little") for word in tree(at, middle, 0) + tree(middle, end, 0))
        return compress(IV, both, 0, 64, PARENT | top)

    return b"".join(word.to_bytes(4, "little") for word in tree(0, len(data), ROOT)).hex()


def fingerprint(genome, kind, version):
    """How the computers name a picture. An app compares it with the picture that it gets."""
    return blake3(f"{genome}\n{kind}\n{version}".encode())[:32]


# Two fingerprints as the service that owns them has recorded them, so that a mistake above is noticed. They're from its
# repository, entorhinal: test-vectors/agent-identity-reads-v1/avatar-read.json.
assert fingerprint("a" * 2048, "creature.classic", 2) == "b4c04a5d931e65a48e022b8943678d55"
assert fingerprint("c" * 2048, "creature.classic", 1) == "ffe5d0307758b4e1a32a10dc101e711e"


def id_of(name):
    return "agent_" + digest("fonso", name)[:16]


def box_of(computer):
    return digest("box", computer)[:32]


class Fonso:
    def __init__(self, number, name, computer, tag, project):
        self.name, self.computer, self.tag, self.project = name, computer, tag, project
        self.id = id_of(name)
        # Any bytes are a picture.
        kind, version = PICTURES[number % len(PICTURES)]
        genome = "".join(digest("genome", name, part) for part in range(GENOME_BYTES // 32))
        self.picture = {"fingerprint": fingerprint(genome, kind, version), "type": kind, "version": version}
        self.genome = genome
        # Since when it rests. None while it works.
        self.idle_since = STARTS_AT - 40 * MINUTE
        self.words = None
        # The lane in which it waits for something, and for what.
        self.waits = None
        self.lanes = []


class Computer:
    def __init__(self, id, name):
        self.id, self.name = id, name
        self.key = digest("key", id)
        self.run = digest("run", id)[:32]
        self.scope = digest("scope", id)
        self.change = 1
        self.questions, self.cards = [], []


fonsos = {row[0]: Fonso(number, *row) for number, row in enumerate(FONSOS)}
computers = {id: Computer(id, name) for id, name in COMPUTERS}
steps = []


# ---- The replies, each from its sample ----


def names():
    reply = sample("agent-identity-reads-v1/fleet-identity.json")[0]["reply"]
    row = reply["result"]["agents"][0]
    rows = []
    for fonso in fonsos.values():
        new = copy.deepcopy(row)
        new.update(agentId=fonso.id, displayName=fonso.name, tag=fonso.tag, role="head")
        new["avatar"] = fonso.picture
        new["project"] = {"id": "pj-" + digest(fonso.project)[:8], "name": fonso.project}
        new.pop("workspace")
        rows.append(new)
    reply["result"].update(agents=rows, incarnation=digest("names")[:16], token=digest("names")[:16] + ":6")
    return reply


def pictures(computer):
    """What the pictures of all Fonsos at one computer are drawn from."""
    avatars = [{"agentId": fonso.id, "genome": fonso.genome, **fonso.picture} for fonso in its_fonsos(computer)]
    return {"result": {"avatars": avatars, "generation": 6, "incarnation": digest("names")[:16]}}


def places(computer):
    reply = sample("agent-sessions-v1/where-many-hub-startup.json")[1]["reply"]
    rows = []
    for fonso in fonsos.values():
        rows.append({
            "agent_id": fonso.id, "cut_id": None, "epoch": 1, "holder": box_of(fonso.computer), "holder_box": box_of(fonso.computer),
            "holder_name": computers[fonso.computer].name, "known": True, "read_at_ms": 700, "stale": False,
            "status": "held_here" if fonso.computer == computer.id else "held_elsewhere",
        })
    reply["result"]["agents"] = rows
    return reply


def fleet_row(fonso):
    row = copy.deepcopy(sample("fleet-two-call-v3/core-served.json")["full"]["result"]["agents"][1])
    lane = row["board"]["lanes"][0]
    row.update(agentId=fonso.id, activity="idle" if fonso.idle_since else "busy")
    row["activityAtMs"] = fonso.idle_since or STARTS_AT
    row["latestActivityMs"] = row["activityAtMs"]
    row["pendingAskCount"] = sum(question["asker"] == fonso.name for question in computers[fonso.computer].questions)
    row["project"] = {"id": "pj-" + digest(fonso.project)[:8], "roots": ["/projects/" + fonso.project.lower().replace(" ", "-")]}
    row["residence"]["session"] = "ses_" + digest("session", fonso.name)[:20]
    row["work"] = {"campaigns": 0, "consults": 0, "masons": 0, "sidekicks": 0}
    board = row["board"]
    if fonso.words is None:
        for member in ("statusState", "statusText", "updatedAtMs"):
            board.pop(member)
    else:
        board.update(statusText=fonso.words, updatedAtMs=STARTS_AT)
    board["lanes"] = [
        {**lane, "laneId": "ln_" + digest(fonso.name, title)[:8], "title": title, "done": done, "active": active, "blocked": 0, "onUser": 0, "pending": pending, **waits(fonso, title)}
        for title, done, active, pending in fonso.lanes
    ]
    return row


def its_fonsos(computer):
    return [fonso for fonso in fonsos.values() if fonso.computer == computer.id]


def fleet(computer):
    rows = [fleet_row(fonso) for fonso in its_fonsos(computer)]
    return {"result": {"agents": rows, "token": f"{computer.run}:{computer.change}", "unchanged": False, "unreadNoticeCount": 0}}


def fleet_notice(computer, kind, changed):
    notice = sample("fleet-status-watch/changes.json")
    notice.update(kind=kind, cursor=f"{computer.run}:{computer.change}", agents=[fleet_row(fonso) for fonso in changed])
    return notice


def waits(fonso, title):
    """The step in which something goes on stands still while its Fonso waits for something."""
    if fonso.waits is None or fonso.waits["lane"] != title:
        return {}
    return {"active": 0, "blocked": 1, "onUser": int("question" in fonso.waits)}


def board(fonso):
    """The whole board of a Fonso, with a version that is made of what stands on it."""
    reply = sample("board-agent-v1/state.json", BOARDS)
    said, some_lane = reply["blocks"][0], reply["laneBlocks"][0]
    reply["blocks"] = [] if fonso.words is None else [{**said, "digest": {"title": fonso.words}, "props": {"text": fonso.words}, "updatedAtMs": STARTS_AT}]
    reply.update(agentId=fonso.id, servedBlocks=len(reply["blocks"]), totalBlocks=len(reply["blocks"]), laneBlocks=[])
    for title, done, active, _ in fonso.lanes:
        items = []
        for number, text in enumerate(LANES[title]):
            state = "done" if number < done else "active" if number < done + active else "pending"
            item = {**some_lane["items"][0], "id": "it_" + digest(fonso.name, title, number)[:16], "state": state, "text": text}
            item["changed_at_ms"] = item["content_changed_at_ms"] = STARTS_AT - HOUR
            if state == "active" and waits(fonso, title):
                item.update(state="blocked", wait=wait(fonso.waits))
            items.append(item)
        reply["laneBlocks"].append({
            **some_lane, "id": "ln_" + digest(fonso.name, title)[:16], "items": items, "title": title,
            "status": "Done" if done == len(items) else "In progress", "updated_at_ms": STARTS_AT - HOUR,
        })
    reply["version"] = "bv2-" + digest(json.dumps(reply, sort_keys=True))[:32]
    return reply


def wait(what):
    """For a question to the person, or for a step of another Fonso that waits for one."""
    if "question" in what:
        return {"on": "user", "ref": "ask:" + what["question"], "ref_state": "pending", "since_ms": what["since"]}
    other = fonsos[what["fonso"]]
    question = next(question for question in computers[other.computer].questions if question["id"] == what["behind"])
    return {
        "agent_id": other.id, "display_name": other.name, "on": other.name, "ref": f"peer:{other.id}", "ref_state": "pending",
        "since_ms": what["since"],
        "root": {
            "agent_id": other.id, "kind": "ask", "ref": "ask:" + question["id"], "since_ms": question["asked_at"],
            "ask": {"asked_at_ms": question["asked_at"], "id": question["id"], "question": question["text"]},
        },
    }


def board_notice(computer, some):
    boards = [{"agentId": fonso.id, "version": board(fonso)["version"]} for fonso in some]
    return {**sample("board-wait-root-v1/versions-watch.json", BOARDS), "boards": boards, "cursor": stamps(computer)["cursor"]}


def stamps(computer):
    return {
        "asOf": {"incarnation": computer.run, "seq": COUNT},
        "cursor": {"incarnation": computer.run, "scope": computer.scope, "seq": COUNT},
    }


def question_row(question, state="open"):
    """A question as it is in one of its states, which all have one record."""
    row = copy.deepcopy(sample("fed-app-reads-v1/ask.list_pending_for_user.json")["reply"]["result"][0])
    row.pop("asOf")
    asker = question["asker"]
    row.update(
        requestID=question["id"], askerAgentID=id_of(asker), askerSessionID="ses_" + digest("session", asker)[:20],
        question=question["text"], blocking=question["stops"], askedAt=question["asked_at"], revision=1,
    )
    row.update(copy.deepcopy(question["more"]))
    if "asked" in state:
        row["thread"] = [{"who": "user", "text": "@requestText", "atMs": "@atMs"}]
    if "kept" in state:
        row["kept_for_later"] = {"at_ms": STARTS_AT}
    if state == "answered":
        # What the person has said goes back into the record, as the service does it.
        row.update(answeredAt=STARTS_AT, answeredAtMs=STARTS_AT, answer="@answer")
        for one_round in row.get("rounds", []):
            asked = one_round["questions"]
            one_round["answers"] = {one["id"]: {"source": "person", "value": "@answers." + one["id"]} for one in asked}
    if state == "elsewhere":
        row.update(answeredAt=question["elsewhere_at"], answeredAtMs=question["elsewhere_at"], answer=question["elsewhere"])
    if state == "dismissed":
        row.update(canceledAt=STARTS_AT, resolution="dismissed", resolutionAtMs=STARTS_AT)
    return row


def questions(computer, states):
    """The list with every question in its state. One that is over isn't in it."""
    rows = []
    for question, state in zip(computer.questions, states):
        if state != "over":
            rows.append({**question_row(question, state), "asOf": stamps(computer)["asOf"]})
    return {"result": rows}


def questions_notice(computer, changed):
    rows = [{"row": question_row(question), "version": COUNT} for question in changed]
    return {"changed": rows, "ids": [question["id"] for question in computer.questions], "kind": "changes", **stamps(computer)}


def card_row(card):
    row = copy.deepcopy(sample("consent-watch-pending-v1/live-02-created.json")["card"])
    row.pop("expiresInMs")
    asker = card["asker"]
    row.update(
        elicitationId=card["id"], title=card["title"], prompt=card["title"], createdAtMs=card["at"], expiresAtMs=card["until"],
        materialDamage=True, default="deny", onExpiry="deny",
    )
    row["facts"] = [{"label": label, "value": value} for label, value in card["facts"]]
    row["options"] = [
        {"id": "allow", "label": "Send it", "effect": "grant", "require_presence": True},
        {"id": "deny", "label": "Don't send it", "effect": "decline"},
    ]
    row["subject"] = {"agentId": id_of(asker), "headAgentId": id_of(asker), "label": asker}
    row["scope"], row["target"] = {}, {"kind": "app", "label": "Recipe box"}
    return row


def cards(computer, over=()):
    rows = [card_row(card) for card in computer.cards if card["id"] not in over]
    return {"result": {"records": rows, "revision": f"pending-v1:{computer.change}{len(over)}:{computer.run}"}}


def rooms(computer):
    reply = sample("desktop-operator-v1/rooms-list-for-user.json")["reply"]
    if computer.id != "workshop":
        reply["result"]["rooms"] = []
        return reply
    room = reply["result"]["rooms"][0]["room"]
    room.update(roomId="rm_kitchen_table", title="Kitchen table", createdAt=STARTS_AT - HOUR, updatedAt=STARTS_AT - HOUR, stateChangedAt=STARTS_AT - HOUR, startDeadlineAt=STARTS_AT)
    room["createdBy"]["sessionId"] = "ses_" + digest("session", "Quill")[:20]
    return reply


# ---- The files and the index ----


def write(computer, at, operation, body, more=""):
    return write_as(computer, f"{operation}.{at // SECOND:03}{more}", body)


# What comes of what the person does, and which file stands in for another one when it was done.
changes, instead, posts = [], {}, []


def stands_in(file, fact, other):
    """From the moment when the fact holds, the other file takes the place of this one."""
    if file != other:
        instead.setdefault(file, {})[fact] = other


def states_of(question):
    """The ways a question can be in the list, each with what leads from there to another one."""
    can = question["can"]
    states = {"open": {fact: fact for fact in can}}
    for fact in can:
        states[fact] = {other: "asked kept" for other in can if other != fact}
    if len(can) == 2:
        states["asked kept"] = {}
    for leads_to in states.values():
        leads_to["over"] = "over"
    return {**states, "over": {}}


def write_questions(computer, at):
    """The list as it is now, in each way that the person can have changed it."""
    files = {}
    all_states = [states_of(question) for question in computer.questions]
    for states in itertools.product(*all_states):
        names = [question["id"].removeprefix("ask_") for question in computer.questions]
        more = "".join(f".{state.replace(' ', '-')}-{name}" for name, state in zip(names, states) if state != "open")
        files[states] = write(computer, at, "ask.list_pending_for_user", questions(computer, states), more)
    for states, file in files.items():
        for place, question in enumerate(computer.questions):
            for fact, state in all_states[place][states[place]].items():
                stands_in(file, f"{question['id']} {fact}", files[(*states[:place], state, *states[place + 1:])])
    return files[tuple("open" for _ in computer.questions)]


def ask(computer, question):
    """The question itself, and everything that the person can do with it. Returns the file that `ask.get` begins with."""
    id = question["id"]

    def file(state):
        name = "" if state == "open" else "." + state.replace(" ", "-")
        return write_as(computer, f"ask.get.{id.removeprefix('ask_')}{name}", {"result": question_row(question, state)})

    ends = ("answered", "dismissed")
    for state, facts in {**states_of(question), **({"elsewhere": {}} if "elsewhere" in question else {})}.items():
        if state == "over":
            continue
        for end in ends:
            stands_in(file(state), f"{id} {end}", file(end))
        for fact, other in facts.items():
            if fact != "over":
                stands_in(file(state), f"{id} {fact}", file(other))

    def change(operation, reply, **what):
        name = f"{operation}.{id.removeprefix('ask_')}{what.pop('name', '')}"
        changes.append({
            "computer": computer.id, "call": f"{operation} {id}", "reply": write_as(computer, name, {"result": reply}), **what,
            "tells": ["ask.watch_pending_for_user"],
        })

    answered = sample("ask-form-v1/replies.json", QUESTIONS)["persist_answer_conflict"]["delivery"]
    delivery = {**answered, "answer": "@answer", "ask_id": id}
    change("ask.persist_answer", {"ok": True, "request": question_row(question, "answered"), "delivery": delivery}, makes=[f"{id} answered", f"{id} over"])
    change("ask.resolve_user_ask_checked", {"ok": True, "request": question_row(question, "dismissed")}, makes=[f"{id} dismissed", f"{id} over"])
    if "asked" in question["can"]:
        change("ask.request_clarification", {"thread": question_row(question, "asked")["thread"]}, makes=[f"{id} asked"])
    if "kept" in question["can"]:
        # A note that is null takes it back. One that isn't there doesn't.
        change("ask.keep_for_later", {"id": id, "kept_for_later": None}, name=".back", when={"note": None}, ends=[f"{id} kept"])
        change("ask.keep_for_later", {"id": id, "kept_for_later": {"at_ms": STARTS_AT}}, makes=[f"{id} kept"])
    # For what is left, the service isn't ready. An app has to be able to show that, too.
    for operation, fact in (("ask.request_clarification", "asked"), ("ask.keep_for_later", "kept")):
        if fact not in question["can"]:
            changes.append({"computer": computer.id, "call": f"{operation} {id}", "reply": None})
    return file("open")


def approve(computer, card):
    """The approval itself, and its answer. Returns the file that `consent.get` begins with."""
    row = {**card_row(card), "expiresInMs": card["until"] - card["at"]}
    answered = {**row, "state": "answered", "answeredAtMs": card["at"], "answeredChoiceId": "@choiceId"}
    here = write_as(computer, "consent.get.recipe_book", {"result": row})
    stands_in(here, f"{card['id']} over", write_as(computer, "consent.get.recipe_book.answered", {"result": answered}))
    reply = {"result": {"ok": True, "alreadyAnswered": False, "elicitation": answered}}
    changes.append({
        "computer": computer.id, "call": f"consent.answer {card['id']}", "reply": write_as(computer, "consent.answer.recipe_book", reply),
        "makes": [f"{card['id']} over"], "tells": ["consent.watch_pending"],
    })
    return here


def boards(computer, at, some):
    """The boards of these Fonsos and what a new watch of each says."""
    answers, opens, notices = {}, {}, {}
    for fonso in some:
        name = "." + fonso.name.split()[0].lower()
        answers[f"board.state {fonso.id}"] = write(computer, at, "board.state", {"result": board(fonso)}, name)
        notice = write(computer, at, "board.versions_watch", board_notice(computer, [fonso]), name)
        opens[f"board.versions_watch {fonso.id}"] = notices[f"board.versions_watch {fonso.id}"] = [notice]
    return answers, opens, notices


def write_as(computer, name, body):
    path = WORLD / computer.id / f"{name}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(body, ensure_ascii=False, indent=1) + "\n")
    return f"{computer.id}/{name}.json"


def step(at, id, **what):
    steps.append({"at": at, "computer": id, **what})


def begin(computer):
    def file(operation, body, more=""):
        return write(computer, 0, operation, body, more)

    resync = {"kind": "resync", **stamps(computer)}
    proof = next(case["reply"] for case in sample("android-proof-v1.1/own-proof-read.json")["cases"] if case["id"] == "accepted")
    some_answers, some_opens, _ = boards(computer, 0, its_fonsos(computer))
    some_answers.update({f"ask.get {question['id']}": ask(computer, question) for question in computer.questions})
    step(0, computer.id, reachable=True, answers={
        **some_answers,
        "agent.fleet_identity": file("agent.fleet_identity", names()),
        "agent.avatar_read": file("agent.avatar_read", pictures(computer)),
        "agent.where_many": file("agent.where_many", places(computer)),
        "fleet.status": file("fleet.status", fleet(computer)),
        "ask.list_pending_for_user": write_questions(computer, 0),
        "consent.list_pending": file("consent.list_pending", cards(computer)),
        "rooms.list_for_user": file("rooms.list_for_user", rooms(computer)),
        "callosum.own_proof_read": file("callosum.own_proof_read", proof),
    }, opens={
        **some_opens,
        "agent.fleet_identity_watch": [file("agent.fleet_identity_watch", {"changed": True})],
        "agent.where_watch": [file("agent.where_watch", {"changed": True})],
        "fleet.status_watch": [file("fleet.status_watch", fleet_notice(computer, "resync", its_fonsos(computer)))],
        "ask.watch_pending_for_user": [file("ask.watch_pending_for_user", resync)],
        "consent.watch_pending": [file("consent.watch_pending", {"type": "reread"})],
        "rooms.watch_for_user": [file("rooms.watch_for_user", {**resync})],
    })


def change(at, id, fonsos_changed=(), question=None, gone_question=None, card=None, gone_card=None, says=True, **more):
    """Something is another way at a computer from now on. Nobody hears a notice of one that is silent (says=False)."""
    computer = computers[id]
    computer.change += 1
    answers, opens, notices = {}, {}, {}
    if fonsos_changed:
        answers["fleet.status"] = write(computer, at, "fleet.status", fleet(computer))
        everybody = fleet_notice(computer, "resync", its_fonsos(computer))
        opens["fleet.status_watch"] = [write(computer, at, "fleet.status_watch", everybody, ".opens")]
        some = fleet_notice(computer, "changes", [fonsos[name] for name in fonsos_changed])
        notices["fleet.status_watch"] = [write(computer, at, "fleet.status_watch", some)]
        for all_of_them, new in zip((answers, opens, notices), boards(computer, at, [fonsos[name] for name in fonsos_changed])):
            all_of_them.update(new)
    if question or gone_question:
        answers["ask.list_pending_for_user"] = write_questions(computer, at)
        one = question or gone_question
        answers[f"ask.get {one['id']}"] = ask(computer, one) if question else f"{id}/ask.get.{one['id'].removeprefix('ask_')}.elsewhere.json"
        opens["ask.watch_pending_for_user"] = [write(computer, at, "ask.watch_pending_for_user", {"kind": "resync", **stamps(computer)}, ".opens")]
        notice = questions_notice(computer, [question] if question else [])
        notices["ask.watch_pending_for_user"] = [write(computer, at, "ask.watch_pending_for_user", notice)]
    if card or gone_card:
        answers["consent.list_pending"] = write(computer, at, "consent.list_pending", cards(computer))
        if card:
            answers[f"consent.get {card['id']}"] = approve(computer, card)
            without = write(computer, at, "consent.list_pending", cards(computer, [card["id"]]), ".over")
            stands_in(answers["consent.list_pending"], f"{card['id']} over", without)
        cursor = {"instance": computer.run, "version": COUNT}
        if card:
            notice = {"card": card_row(card), "cursor": cursor, "type": "changed"}
        else:
            notice = {"cursor": cursor, "elicitation_id": gone_card["id"], "type": "removed"}
        notices["consent.watch_pending"] = [write(computer, at, "consent.watch_pending", notice)]
    step(at, id, **more, answers=answers, opens=opens, **({"notices": notices} if says else {}))


# ---- The story ----


def tell():
    def state(name, idle=None, words=None, lanes=None, waits=None):
        fonso = fonsos[name]
        fonso.waits = waits
        fonso.idle_since = None if idle is None else STARTS_AT - idle
        if words is not None:
            fonso.words = words
        if lanes is not None:
            fonso.lanes = lanes

    state("Quill", 12 * MINUTE, "The tables for the north harbour are done.", [("North harbour", 4, 0, 0), ("South harbour", 1, 0, 3)])
    state("Ember", None, "Comparing last year's floods with the forecast", [("Flood marks", 2, 1, 2)])
    state("Moss", None, "Writing down how the grafting works", [("Grafting guide", 3, 1, 1)])
    state("Juniper", 30 * HOUR, "All the apple trees are counted.")
    state("Pebble", 3 * HOUR)
    early = {"id": "ask_harbour_light", "asker": "Pebble", "can": ["asked", "kept"], "text": "Should the harbour light burn all night?", "stops": False, "asked_at": STARTS_AT - 3 * HOUR, "more": {
        "context": "The fishermen come home at four. Until now it goes out at midnight.",
        "whyItMatters": "A light that burns all night needs a new lamp twice a year.",
    }}
    computers["workshop"].questions.append(early)
    state("Tansy", None, "Measuring how far the new lamp reaches", [("New lamp", 2, 1, 1)], waits={
        "lane": "New lamp", "fonso": "Pebble", "behind": "ask_harbour_light", "since": STARTS_AT - 2 * HOUR,
    })
    state("Marlow", 25 * MINUTE, "Every test of the fog horn passes.")
    state("Rook", None, "Drawing the winter sky, one star after the other", [("Winter sky", 7, 1, 12), ("Names of the stars", 3, 0, 2)])
    state("Saffron", 50 * MINUTE, "The southern sky needs a second look.")
    state("Bramble", 2 * HOUR, "The soups are sorted.")
    state("Clover", None, "Turning cups into grams")
    state("Hazel", 28 * HOUR)
    state("Flint", 8 * MINUTE, "The wind gauge answers again.")
    state("Thistle", 6 * HOUR, "Rain since Tuesday.")
    state("Wren", 15 * MINUTE, "The timetable fits on one page now.")
    state("Sorrel", None, "Looking for the shortest way to the coast", [("Routes", 5, 2, 4)])
    state("Birch", 4 * HOUR, "Three stations have a new name.")
    state("Fennel", 52 * HOUR, "One fold after the other.")
    state("Lark", 35 * MINUTE)
    state("Otter of the Seven Rivers", 90 * MINUTE, "השלום מגיע עם הזרם")
    # A form with a question of each kind. It doesn't wait for ever: in two hours the Fonso goes on by itself.
    kinds = sample("ask-form-v1/records.json", QUESTIONS)["kinds_get"]
    form = {"id": "ask_weather_report", "asker": "Flint", "can": ["kept"], "text": "How should the weather report look?", "stops": False, "asked_at": STARTS_AT - 20 * MINUTE, "more": {
        "answerKind": "form", "title": "How should the weather report look?", "whyItMatters": "The first report goes out tonight.",
        "reversibility": 0.8, "silencePolicy": {**kinds["silencePolicy"], "waitUntil": STARTS_AT + 2 * HOUR}, "round": 1,
        "rounds": [{"round": 1, "questions": [
            {"id": "when", "kind": "single", "title": "When does it go out?", "subtitle": "The gauges are read once an hour.", "recommended": "evening", "options": [
                {"id": "morning", "label": "In the morning"}, {"id": "evening", "label": "In the evening", "detail": "With the wind of the whole day."},
            ]},
            {"id": "what", "kind": "multi", "title": "What is in it?", "recommended": ["wind", "rain"], "options": [
                {"id": "wind", "label": "Wind"}, {"id": "rain", "label": "Rain"}, {"id": "clouds", "label": "Clouds"}, {"id": "moon", "label": "The moon"},
            ]},
            {"id": "name", "kind": "text", "title": "What is it called?", "recommended": "Wind and rain"},
            {"id": "greeting", "kind": "long_text", "title": "What stands above it?", "subtitle": "A few friendly words.", "recommended": ""},
            {"id": "days", "kind": "number", "title": "How many days ahead?", "integer": True, "min": 1, "max": 7, "step": 1, "recommended": 3, "unit": "days"},
        ]}],
    }}
    several = {"id": "ask_soup_order", "asker": "Bramble", "can": ["kept"], "text": "Which soup comes first in the book?", "stops": False, "asked_at": STARTS_AT - 2 * HOUR, "more": {
        "answerKind": "single", "options": [
            {"label": "Pumpkin", "description": "It's the one that everybody asks for.", "recommended": True}, {"label": "Leek"}, {"label": "Lentils", "tradeoff": "Then the pictures have to be taken anew."},
        ],
    }}
    computers["studio"].questions += [form, several]
    posts.append({"computer": "workshop", "room": "rm_kitchen_table", "text": "Is there still some soup for the harbour?"})
    # The service for the rooms isn't ready, however often the phone tries. So the post stays on its way.
    changes.append({"computer": "workshop", "call": "rooms.post rm_kitchen_table", "reply": None})
    for computer in computers.values():
        begin(computer)

    state("Quill", None, "Reading the soundings of the south harbour", [("North harbour", 4, 0, 0), ("South harbour", 1, 1, 2)])
    change(4 * SECOND, "workshop", ["Quill"])

    state("Moss", None, "Drawing the third graft", [("Grafting guide", 4, 1, 0)])
    change(8 * SECOND, "workshop", ["Moss"])

    asked = {
        "id": "ask_flood_line", "asker": "Ember", "can": [], "text": "Last year's flood stood higher than every mark on the wall. Shall I draw a new line?",
        "stops": True, "asked_at": STARTS_AT + 12 * SECOND, "elsewhere": "Draw a new line", "elsewhere_at": STARTS_AT + 55 * SECOND,
        "more": {"answerKind": "single", "options": [{"label": "Draw a new line", "recommended": True}, {"label": "Leave the wall as it is"}]},
    }
    computers["workshop"].questions.append(asked)
    state("Ember", -12 * SECOND, "Waiting for a word about the flood line", waits={"lane": "Flood marks", "question": asked["id"], "since": asked["asked_at"]})
    change(12 * SECOND, "workshop", ["Ember"], question=asked)

    state("Rook", -18 * SECOND, "The winter sky is finished.", [("Winter sky", 20, 0, 0), ("Names of the stars", 3, 0, 2)])
    change(18 * SECOND, "studio", ["Rook"])

    step(22 * SECOND, "attic", reachable=False)

    # Its yes needs a check that it's really the person.
    card = {
        "id": "el_4", "asker": "Clover", "title": "Send the recipe book to the printer?", "facts": [("Pages", "212"), ("Copies", "3")],
        "at": STARTS_AT + 28 * SECOND, "until": STARTS_AT + 28 * SECOND + 2 * HOUR,
    }
    computers["studio"].cards.append(card)
    state("Clover", -28 * SECOND, "The recipe book is ready for the printer")
    change(28 * SECOND, "studio", ["Clover"], card=card)

    # The attic has gone on while nobody could see it.
    state("Sorrel", -31 * SECOND, "The shortest way goes along the river.", [("Routes", 7, 0, 4)])
    state("Lark", None, "Folding a boat that floats")
    change(36 * SECOND, "attic", ["Sorrel", "Lark"], says=False, reachable=True)

    # Somebody has answered at the computer.
    computers["workshop"].questions.remove(asked)
    state("Ember", None, "Painting the new flood line")
    change(55 * SECOND, "workshop", ["Ember"], gone_question=asked)

    computers["studio"].cards.remove(card)
    state("Clover", None, "Packing the recipe book")
    change(65 * SECOND, "studio", ["Clover"], gone_card=card)

    step(72 * SECOND, "attic", reachable=False, restarts=True)
    step(84 * SECOND, "attic", reachable=True)

    state("Quill", -90 * SECOND, "Both harbours are done.", [("North harbour", 4, 0, 0), ("South harbour", 4, 0, 0)])
    change(90 * SECOND, "workshop", ["Quill"])


def moments():
    """The names of all members that hold a moment. Every moment of this story is close to its beginning, and no other number is."""
    names = set()

    def look(value, name=None):
        if isinstance(value, dict):
            for name, inner in value.items():
                look(inner, name)
        elif isinstance(value, list):
            for inner in value:
                look(inner, name)
        elif isinstance(value, int) and abs(value - STARTS_AT) < 400 * 24 * HOUR:
            names.add(name)

    for file in WORLD.rglob("*.json"):
        look(json.loads(file.read_text()))
    return sorted(names)


# Which parameter of an operation names the one thing that a call is for.
NAMES = {
    "ask.get": "requestID",
    "ask.keep_for_later": "id",
    "ask.persist_answer": "requestID",
    "ask.request_clarification": "requestID",
    "ask.resolve_user_ask_checked": "requestID",
    "board.state": "agentId",
    "board.versions_watch": "agentIds",
    "consent.answer": "elicitationId",
    "consent.get": "elicitationId",
    "rooms.post": "roomId",
}


def main():
    readme = (WORLD / "README.md").read_text() if (WORLD / "README.md").exists() else None
    shutil.rmtree(WORLD, ignore_errors=True)
    WORLD.mkdir()
    if readme is not None:
        (WORLD / "README.md").write_text(readme)
    tell()
    index = {
        "mark": "alfonso-demo-world: never in a release",
        "format": 3,
        "starts_at": STARTS_AT,
        "still_at": 45 * SECOND,
        "delay": 40,
        # A time of its own: a picture of it looks the same on every day.
        "clock": "own",
        "moments": moments(),
        "names": NAMES,
        "computers": [{"id": its.id, "key": its.key, "name": its.name, "box": box_of(its.id)} for its in computers.values()],
        "steps": [{key: value for key, value in one.items() if value != {}} for one in steps],
        "changes": changes,
        "instead": instead,
        "posts": posts,
    }
    (WORLD / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n")
    print(f"{len(list(WORLD.rglob('*.json')))} files in {WORLD}")


if __name__ == "__main__":
    main()
