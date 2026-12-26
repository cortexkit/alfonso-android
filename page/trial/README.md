# The trial of the hostile page

A page that a Fonso made can hold words from anywhere. This trial opens a page that tries every way out of the web view that we know, on an emulator, with listeners on the computer that write down what arrives. It says what a page *got*. It can't prove that there is no other way.

- `../src/debug/assets/pages/hostile/`: the page. Its upper half needs no script.
- `listeners.py`: websites with right and wrong certificates, STUN and TURN for calls, and a server for names. Each way has an address of its own.
- `run.py`: opens the page once for each way that would end it, and puts what the page said beside what arrived.

## How to run it

Two APKs come from a build server. With the second one, the same page runs in a web view that refuses nothing. What arrives there shows that the way exists and that the listeners hear it:

```
source scripts/android-env.sh
./gradlew :page:assembleDebugAndroidTest                     # closed.apk
./gradlew -PpageTrial=open :page:assembleDebugAndroidTest    # open.apk
```

They lie in `target/gradle/page/outputs/apk/androidTest/debug/`. Fetch `target/gradle/page/trial/listeners.p12` with them: the APKs trust only the certificates of the same build.

Then an emulator that asks this computer for names, and the runs:

```
emulator -avd <name> -port 5590 -dns-server 127.0.0.1 -tcpdump packets.pcap
page/trial/run.py --serial emulator-5590 --name android10 --apk closed.apk --certificates listeners.p12
page/trial/run.py --serial emulator-5590 --name android10-open --apk open.apk --certificates listeners.p12 --without-rules
page/trial/run.py --table target/trial/*.json
```

## What to keep in mind when reading a result

- **A zero counts only beside a run without rules in which the same way arrived.** Otherwise the listener may be deaf.
- **The allowed website, `web.trial.example`, is this computer, too.** When even it doesn't arrive, something other than our rules has stopped everything.
- **From Android 17 on, give `--at-home`.** Without it, Android itself keeps the app away from the network at home, and nothing arrives.
- The first word of a case says how the page is opened: `net` with network, `full` with network and "Run fully", `none` without network, `open` without any rule. Web views older than 120 get no scripts, but `net` and `full` run them all the same, to show what they would do. `asis` is `net` with that rule kept.
- "got" for `fetch` can be our own empty answer. What arrived decides.
