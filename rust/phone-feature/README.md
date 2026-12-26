# Joining a page to the app

You have written a crate of rules, such as `phone-shells`: it hears events and says what to do, and it has no thread, clock or
connection. This page says how it becomes a page of the app. It takes about half an hour. **You change nothing in `phone-core`.**

The words: a *feature* is a page that the core carries without knowing it. The core holds a box of them, hands each what is for it,
and does what it orders. All of that is the trait [`Feature`](src/feature.rs), with its [events and orders](src/events.rs) and the
[facts](src/facts.rs) that everybody shares. The comments there are the contract; this page is the way through them. A *Fonso* is one
of the person's agents. It lives on one of their computers and can move to another one.

## What you write

| File | What |
|---|---|
| `phone-all/src/<name>.rs` | joins your crate to the trait. It translates and decides nothing |
| `phone-all/src/lib.rs` | `mod <name>;` and one line in `features!`, such as `Shells: shells::Shells;` |
| `phone-all/Cargo.toml` | your crate, under `[dependencies]` |
| `phone-all/tests/behaviour/<name>.rs` | your feature in the toy world |
| `phone-all/tests/behaviour/main.rs` | `mod <name>;` |

Your own crate stays as it is, and never depends on this one. Each operation that you call has to stand in
`phone-wire/src/operations.rs` with the right kind: question, change or watch.

The example is made of three files. **Open them beside this page, and copy the second and the third:**

1. [`phone-small/src/lib.rs`](../phone-small/src/lib.rs), a crate of rules with a watch, a question, a tap, a pause and a choice.
2. [`phone-all/src/small.rs`](../phone-all/src/small.rs), which joins it.
3. [`phone-all/tests/behaviour/small.rs`](../phone-all/tests/behaviour/small.rs), its toy world.

Two features of the app show more than the example. [`shells.rs`](../phone-all/src/shells.rs) has a list that lives, a page over it,
and a tap. [`verify.rs`](../phone-all/src/verify.rs) listens to every computer all the time, opens its page by itself, and has the
person sign.

The example stands in the list behind `#[cfg(feature = "small")]`, because the app doesn't have it. Yours has no such line.

## The file that joins, step by step

**1. Name it.** `NAME` is for ever, because what you keep lies under it: small letters and `-`. `CHANGES` has every change that you
make with a call of your own. `KEEPS` is how many bytes you may keep for a while, often 0. `LASTS` is the same for good, and 0 when you
don't name it. Four more are for the few that need them: `FETCHES` for the catalog in the web, `ALWAYS` for a watch that never makes
room for another one, `SEALS` for the key with which something is sealed, and `LIES_OVER_THE_CHAT` for a page under which the person
still reads the chat.

**2. Choose the three types.** `Open` says which page, for example whose. `Input` is what the person does. `Page` is all that the
screen shows, always whole. The core gives the screen only the newest one, so a slow phone skips some. Put long lists into an `Arc`.

**3. Write `new`.** It gets a `Random`. Keep it if your crate needs something that never comes twice: `random.key()` is a key for the
`request_key` of a change, and `random.bytes::<32>()` is for a seal. Never count in its place, because a count begins anew with each start
of the app. Most features ignore it.

**4. Give out numbers.** The core knows what you order by a `Number`, and none is ever used twice. Your crate has ids of its own, so
keep a [`Numbers`](src/numbers.rs) over an enum with one variant for each kind of id. `give` makes a number, `take` ends it, and `get`
is for a watch, which goes on.

**5. Translate the events.** `hears` gets one event and gives the orders, in the order in which they are to be done.

| Event | Usually means for your crate |
|---|---|
| `Facts` | something in the facts is new. Compare what you need with what you told your crate last: the session, whether the computer answers, where the Fonso is, whether the app is in front |
| `Opened`, `Closed` | the same. **Show something at once, also if it's only "loading"** |
| `Input` | the same |
| `Answered`, `Frame`, `WatchEnded` | an answer, a notice, an end. The body is what the service has sent, whole |
| `WatchStands` | mostly nothing |
| `Tapped`, `Signed`, `Checked`, `Android`, `Registered`, `DepositKey`, `Found`, `Fetched` | the end of what you ordered |
| `Locked` | the phone was locked. Drop what was typed and is secret, and every yes that hasn't left. Most pages have neither |
| `Wakes` | your crate's tick |

**6. Translate the orders.** `Ask`, `Watch` and `Forget` name the session from the facts, never the computer. `Tap` names the computer
and needs no session. Put `Shows` last. Their
type stands in many places, so give it a name: `type Orders = Vec<Order<Open, Page>>;`.

**7. Name the next moment.** `wake_at` is that of your crate. After `Wakes` it has to be a later one, or none.

A crate for several computers at once keeps one session for each, and tells itself of each that has changed. One about a Fonso finds
it with `facts.fonso(id)`: `on` is its computer and `chat` its session there.

## What stands in the facts

**The facts have what the core knows already.** What only a computer knows, a page asks for itself, also when another page asks the same.
Beside the sessions and the offers, some pages need these:

- **A computer:** `vault` is the only name by which its vault is believed. When its vault calls itself something else, don't take over
  the name. `machine` is the id with which the computers speak about each other, as it came with
  the pairing or with the first hello after it. **Two paired computers can have the same.** Then it names neither, so look for all that have
  it and take one only when it's alone.
- **Where a Fonso is:** `on` is the last word about it, and its computer can be silent since then. `now` has the computer only while one
  that answers is sure and nobody objects, and the move to another computer that is under way.
- **A Fonso:** `project_id` says which project it's in, because two can have the same name, and `leads` whether it leads that one.
  `row` is all that its computer says about it: team, workspace, plan, quiet times. No row means that nobody has said anything.
  `next_model` is the model of its next message, and only the open chat says it.
- **What the whole app has to know:** `facts.asks_the_person(&computer)` says that a change which has gone there waits for the person on
  "Verify it's you". `told.technical` is how technical they are. If your feature knows such a thing itself, it says it with
  `Order::Tells`, and names its kind in `TELLS`. Each kind belongs to one feature, so ask whoever has given you the task before you add one.
- **This phone:** `own_device` is what the computers call it when they write down which device has done something.
- **The hires:** `hires` is every hire that the person hasn't put away, also from before the start. A hire is no tap: order `Hire` with the
  request that the crate for hiring makes, and look into the facts for how it goes. `HireAgain` and `HireSeen` are the person's touches on
  one that rests. **As long as `hires` is `None`, don't hire.**
- **The questions that wait:** `questions` has them with their Fonsos, as the bell shows them. A page that lists something which hangs on a
  question can leave it out as long as that stands above it.
- **The notes on the screen:** `open_review` is the review that the person looks at, whichever page has led there, and up to which
  answer of the Fonso its notes are there. For a page that has to know what they have seen.
- **The approvals that wait:** when an answer names a card, `facts.waits(&computer, card)` says whether the person can still answer it,
  and `GoTo::Approval` leads there.

- **The open room:** while a room's page is open, `open_room` has who is in it, how it stands, and what of the person's changes waits there
  or was refused. It comes from the same answers as the page, and a sheet over that page changes nothing about it. `ReadsRoom` has it read
  once more, for a change whose end isn't known. In the toy world, `open_room` and `reads_the_room` are the same.

## What you needn't do

The core keeps these promises for everybody, so don't write anything for them:

- Every `Ask`, `Fetch`, `Tap`, `Sign`, `Check`, `Register`, `DepositKey` and `Find` has exactly one end, unless you forget it. An `Android` has its end also then. Nothing comes for something that is over.
- When a session ends, all questions and watches in it end with `Failure::Lost`, right behind the new `Facts`.
- An order for a session that is over does no harm. It ends with `Lost`.
- All features share three questions and four watches at a computer. The uppermost page goes first and the others wait. The patience
  of a question begins when it leaves. When a computer says nothing for ten seconds, the core looks after it, and the facts say that it's
  silent long before your patience is over. The uppermost page can take a watch from a feature that isn't seen, and that one hears `Lost`.
- A tap is written down before it goes, goes once, and waits half a minute for its computer.
- While the person signs out, nothing goes out.
- What is kept `about` a computer goes when that is unpaired, and everything when the person signs out.

## What you have to do

- **Try again after `Lost` and `TooSlow`,** after a pause, or say on the page that it couldn't be read. Nobody asks again for you.
- **Forget what a closed page doesn't need.** `Closed` ends nothing by itself.
- **Tell `NotSent` and `NotStored` apart,** if your page says why a tap didn't go: with the first one the computer couldn't be reached, with
  the second one the phone's own storage is full or has refused.
- **Read again after `MayHaveRun`,** and never tap a second time by yourself.
- **Never show a computer's own sentence.** A refusal has a code, and the screens have a sentence for it. Its `message` is there for the few
  whose sentence says something that stands nowhere else.
- **Say "too old" only when `offers.of(..)` is `Offer::No`.** In the first seconds of a session it's `NotKnownYet`.

## Taps

`Change::Call` is a change that only you know. It goes once, byte for byte, and what the service answers is yours to read.

- `lane`: `Lane::Free` when it does no harm if two of them arrive in the other order, else `Lane::InTurn("…")` with a name for what
  mustn't be mixed up. No other feature waits for it.
- `check`: when the computer asks its owner before it answers, say how long that can take, up to five minutes. Without it the answer
  has to come within 20 seconds.
- `until`: for a tap that is worth nothing after some moment.

`Change::Known` is **a tap that `phone-changes` has already,** and which knows by itself what it waits for, how long it may take, and
what to do when no answer comes. Give the whole `phone_changes::Tap`; it needs no place in `CHANGES`. It ends like every other one,
with the computer's answer.

`Owes` is for something small that a computer only has to hear some time, such as that the person has read a refusal. It goes until the
computer has heard it, also after a start, and nobody hears of its end. In the toy world, `hears` is the computer that hears it.

When you have to know after an end of the app that something was asked for, order `Keep` with a lasting key **in front of the tap, in
the same answer.** When it can't be written, a `Change::Call` behind it doesn't leave and ends with `NotSent`.

## A question that carries a yes

An answer to a computer's request is a question, too, when its service says so. When the person's yes stops counting while the question
may still wait for its place, for example because the phone was locked, order `TakeBack`. If it hasn't left, it ends with
`Failure::NotSent`, and you know for sure. If it has, nothing happens, and it ends like every other one.

## Something small that a computer only has to hear some time

A notice that was read, one that was put away, and those like it that are muted aren't taps. `Order::Owes` with the computer and one of
these three writes it down, and it goes when the computer is there, also days later and after a new start of the app. Nobody waits for it,
and it has no number and no end. It stands in `facts.owed` at once: **lay that over what the computer has said,** and show it as done. When
the computer refuses it, it leaves `facts.owed`, and `facts.not_owed` has the code. Any other kind of `Owed` is the core's own, and an
order for it leads to a line in the record and to nothing else.

**How long it counts is up to the page.** As long as `is_heard` is false, it counts for whatever the computer says. From then on the
computer's list is the truth again, but only one that knows of it: compare what the list says with what it said before. For the same reason
the person can see something again that they have put away, when its sender has brought it back.

`Order::SawNotices` belongs to the page of the notices alone. It says what a computer's list has, and the core takes the alerts from the
phone's screen that are about notices which don't wait there any more.

In the toy world, `hears_of` is a computer that hears such a thing, and `saw_notices` looks whether what the page says of a list is so.

## A page that opens by itself

`Order::Calls(open)` opens your page over whatever is there, as if the person had. It's for a computer that waits for the person, and
for nothing that can wait. While the app isn't in front it does nothing, so order it again when the facts say `in_front`.

## Pictures of Fonsos

**Everything that is about a Fonso shows its creature.** Order `Portraits` with the number of the page and the whole list of what it
shows: each a Fonso, or a creature that no computer knows yet, in the size of a row or of a head. Give the list when the page opens and
when it has become another one, not with each page. It ends with the page.

The pictures come in the facts, some later than others. `facts.face(&portrait)` says how one looks now. Until it's there, and when nobody
can draw it, that's the quiet circle, so there's nothing to wait for. Put the `Face` into your page.

## The catalog in the web

`Fetch` asks `https://catalog.cortexkit.io` for a path, if your feature says `const FETCHES: bool = true;`. Nobody there learns who asks,
so nothing about the person may stand in the path, such as the words of a search. `Fetched` brings the status, whatever it is, and the
body. Nothing is kept between two of them, so keep yourself what you need twice.

## A watch that always stands

`const ALWAYS` names one watch that has a place of its own at every computer. All other watches of the features share four, and give
way to the uppermost page. It's for a computer that waits for the person, and **only one feature of the app has it:** "Verify it's you".
`list.rs` says so when a second one asks for it.

## Saved resets of a subscription

`facts.saved_resets` has every use that isn't settled, also from before the start of the app, and `may_use` says which button can be
offered. The use itself is a `Change::Known`. When the person has read that nobody knows what became of one, order `ResetIsRead`.

## The rules of Service Connections

Whether such a rule can be removed, only the page of the permissions knows, and only it removes one. Order `ServiceRules` with the number of
your page and the computer's key. From then on `facts.service_rules` has the rules of that computer by their ids, each with whether it can be
removed and how far that is. `GoTo::Removal` opens the question as a sheet over your page. What becomes of it is in the facts again. When
your page doesn't show such rules any more, order it with `None`: until then the core reads that computer's permissions every half minute.

In the toy world, `service_rules` is what a computer's permissions say about its rules, and `removes` is a person who has said yes.

## A permission that your page has made

When a change of yours adds a permission or ends one, order `PermissionsMayDiffer` with the computer's key as soon as that's certain. If the
page of the permissions is open below yours, the core reads that computer's list at once. Otherwise it does nothing.

## Keeping something

| Key | For | Room |
|---|---|---|
| `Key::passing` | what only saves a moment, such as the last list. It's gone after an update of the app, and can be gone at any start | `KEEPS` bytes. What wasn't used for the longest goes first |
| `Key::lasting` | a choice of the person, or what a computer was asked to do and hasn't ended | `LASTS` bytes, all keys and values together. More is refused |
| `Key::sealed` | the same, for what holds a signature or the person's words. Only this phone can read it. The name isn't sealed | shares `LASTS` with the lasting ones |

What lasts is read at each start of the app, so all features together may have 1 MiB. **What is lasting isn't sealed: keep nothing secret
there.** What is sealed opens a moment after the start. A `Find` waits for that by itself, and until its answer you know nothing: don't
take it for "nothing there".

Say in `about` which computer it's about. A `ComputerId` counts only until the app ends, and after the next start the same computer can
have another one. So never write it into a key or a value: use the computer's `key`. `Find` brings back what was kept, as `Found`,
and tells three things apart: `Nothing`, a `Value`, and `Unreadable`, when a sealed line is there and can't be opened any more. If a line
of yours says that something was done, an unreadable one says it, too. For everybody else, `found.value()` makes nothing of it.

## A signature

`Sign` opens Android's prompt with one of the fixed sentences of `Sentence`. Only a page that is uppermost while the app is in front
gets a prompt. Any other one hears `SignEnd::Cancelled` at once. The facts say of each computer whether this phone can sign for it at
all, and `clock_ahead` says how far its clock is ahead. **Two parts of a computer check signatures, and each has its own word:**

| Who checks it | For example | In the facts | Names |
|---|---|---|---|
| the computer itself | "Verify it's you" | `signing` | the session |
| the computer itself, for its services | a plugin that is turned on for all computers | `signing` | nothing of either |
| its vault | the delete of a saved key | `signs_at_vault` | the pairing |

A vault can say `phone_not_registered`, although the core tells every vault the phone's keys in each session. Then order `Register`, and
after `Registered(_, Ok(()))` what was refused can go once more. **A statement for a vault never does:** the person says yes to it anew. A signed permission is another thing. When a service
refuses one because it hasn't heard of this phone's key yet, the same bytes can go again a moment later, and `Register` has nothing to do
with that: it's only about the vault.

## Something that is sealed for a vault

What the person types and nobody but a vault may read is sealed on the phone, with a key of the phone's own. `DepositKey` brings its
private half, if your feature says `const SEALS: bool = true;`. Only one feature of the app may: whoever has the key can save something
in the name of this phone. It comes only while your page lies uppermost. **Order it when everything else for the seal is there, seal when
it comes, and keep it nowhere.**

What was sealed can't be made a second time, so after a lost answer the same bytes go again, and the vault knows them by their id. The
toy world lets no other tap go twice: say so for this one in `may_go_again`.

`Check` is the same without a signature: Android only finds out whether it's the person, for something that nobody else may do who holds
the phone for a moment. Its end is `Checked`, and **only `Checked::Verified` is a yes.** Each `CheckFor` has its own sentence on the
screens, so a new kind needs one: ask for it.

## One of Android's own pages

`Android` opens a page that isn't ours: `Passkey` asks for one or makes one, `SaveFile` lets the person choose where a new file goes,
and `OpenFile` which one is read, at most one byte more than you allow. As for a signature, only the uppermost page in front gets one,
one at a time, and any other hears `Cancelled` at once.

**Its end always comes, once: also after `Forget`, after `Closed`, and after `Locked`.** A passkey may have been made, or the file
written, in the moment in which the page was closed. So don't forget the number yourself: `Numbers::number_of` gives it without ending
it. The bytes come and go as `WipedBytes`, which overwrite themselves with their last copy and stand in no debug text. If you copy them,
wiping the copy is up to you.

## Rows in the bell

What waits for the person at your feature can stand in the bell, above everything else, and counts there. Give the rows in
`fn waits(&self) -> Arc<[Waits<Open>]>`: a code for which the screens have the sentence, the computer's key, since when, and what your
page is opened with after a tap. **Make a new `Arc` only when the rows are others,** because it's asked after each event. No two rows may
have the same code, computer and moment. When nothing waits any more, give none.

## A card that is your page

Some approvals are answered on a page of their own. If `phone-approval` names that kind in `Kind::own_page`, take it in
`fn of_a_card(kind, computer, card) -> Option<Open>`. The core then opens your page wherever the person has come from: the list, the
bell or an alert. It hands over only the names of the computer and the card, so your page reads the card itself.

## The test

Your feature lives in the [toy world](src/world/mod.rs) for a thousand short lives, with computers that answer late, twice, wrongly or
not at all, that restart, refuse and go, and an app that ends at any moment. You bring a `Toy`:

- what your computers have, and what they say to a question (`answers`), a watch (`frame`) and a tap (`changes`),
- how that changes by itself (`moves`),
- what the person opens and does (`opens`, `does`), with a `Dice` for everything that happens by chance,
- what only you promise, after each step (`holds`),
- and whether the page is right when all is calm (`is_right`). **This one finds the most mistakes, so make it strict:** compare the
  page with what your computers have.

For a single case, a test can make the facts by hand. **Take every computer from `phone_feature::world::computer(number, name,
session)`,** and name only what is another thing in this test: `Computer { offers, ..computer(1, "studio", Some(5)) }`. Then the next
fact that computers get doesn't touch your test. `world::fonso` is the same for a Fonso, and `Facts::default()` for the rest.

A few more are for those that need them: `fetches` is what the catalog says, `refuses` is a watch that an older computer doesn't
have, `ends` is one that a service ends by itself, `waiting` are the cards that wait for the person, `is_now` tells the time to
computers in which something runs out, `may_sign`, `may_sign_at_vault` and `signs` are the person's key, `registers` is a vault that
hears of it, `deposit_key` and `may_go_again` belong to a seal,
and `has_a_passkey`, `saves_a_file` and `chooses_a_file` are what the person has at Android's own pages. All ends of those come by chance,
and a tap on a row of the bell, too. A feature that asks without an open page says
so in `works_alone`.

If your page can be missing or say "couldn't be read" at the end of a life, **count how often it was right and how often a tap has
arrived,** as `verify.rs` and `shells.rs` do. Otherwise a page that never opens passes every test.

```rust
#[test]
fn it_keeps_every_promise() {
    run(|_| Computers::default(), 0..1_000);
}
```

When a life breaks a promise, the message has its seed, the [`Promise`](src/world/mod.rs) and the last steps. `run_one` with the same
seed lives it once more. The tests of `phone-all/tests/behaviour/list.rs` look at the whole list by themselves: no two features have
the same name or the same change, and all of them together keep little.

Run your test with:

```sh
cd rust && cargo test -p phone-all <name>
```

## The screens

They see `Open`, `Input` and `Page` of `phone-all`, which get your types from the one line in the list. A command with
`OnFeature::Open` opens the page, and **the id of that command is the number of the page.** The screen says with `OnFeature::OnTop` which
page lies uppermost, and with `OnFeature::Close` that the person has left. Several features can have a page open at the same time, but
each has one at most. When a new core starts, the screens open their pages once more.

**Sentences** belong to the screens. A page says what is so, and never in words for a person.
