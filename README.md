# Alfonso for Android

Alfonso is the app for your Fonsos, the long-lived AI partners that run on your own computers. This repository holds the Android app: phones with Android 10 and newer.

> [!WARNING]
> **Not released yet.** There is no package to install, and it hasn't been tried on many phones. What is here changes every day, also what the app keeps on the phone.

It needs a computer that runs [CortexKit](https://cortexkit.io). Without one, the app shows a demo with invented Fonsos.

The licence is [MIT](LICENSE). How to report a vulnerability, and what the app promises, is in [SECURITY.md](SECURITY.md).

## Build and install

You need Java 21 and the Android SDK with `platform-tools`, `platforms;android-37.2`, `build-tools;37.0.0` and `ndk;29.0.14206865`. Then, with a phone on the cable that allows USB debugging:

```
source scripts/android-env.sh        # finds Java, the SDK and the NDK
./gradlew :app:installDebug          # builds "Alfonso debug" and puts it on the phone
```

The debug app has a name of its own, so it stands beside a released Alfonso. It brings a second icon, "Alfonso try", for the parts that have no page yet: scanning a code, photos, files, PDFs and videos. `./gradlew :app:assembleRelease` builds the small, unsigned release app below `target/gradle/app/outputs/apk/release/`; signing is a step of its own (`signing/README.md`).

## Where things are

- `app/`: the app itself. `app/allowed-in-apk.txt` lists what the finished app may ask for and offer to other apps.
- `design/`: typefaces, colors, sizes and distances.
- `diagram/`: draws the diagrams of a reply. It has a Rust workspace of its own and makes a second native library, which is loaded at the first diagram.
- `drawing/`: a photo, large, and the board to draw on it or on an empty sheet. It gets a picture's file and gives a new one back, in which what was covered is gone. Its rules are plain Kotlin.
- `host/`: what only Android can do for the core: keys that never leave the phone, the phone's networks, and whether the app is in front.
- `call/`: what only Android can do for a call with a Fonso: the connection to the voice's provider, the sound, the camera, and the call as Android knows it. The core decides, `call/` does it. Its tests bring a provider of their own.
- `calls/`: the page of a call, its small form above the other pages, and the page of a call that is over.
- `scan/`: reads the code that a computer shows for a pairing. A page puts its picture on the screen and hears the text.
- `sheets/`: opens what Android shows over the app for the core, one page at a time: the check of the person, passkeys, Google's list of accounts, the browser. No screen has to do anything for it.
- `files/`: takes in photos and files that a person picks, and makes photos anew, so that the place where they were taken never goes along.
- `exchange/`: everything that comes in from other apps and goes out to them: a picked file until it's in its field, what another app shares, the Fonsos in Android's own share sheet, sharing, saving and copying.
- `viewer/`: shows a PDF and a video. Both can come from anybody, so no byte of them is read by the app's own process: a PDF by a service that may do nothing else, a video by Android's player. `viewer/samples/make.py` makes the files for its tests.
- `voice/`: records what a person says into a file, and knows the rules of the button that is held for it. It has no screen.
- `push/`: alerts. Google's messages come in here, notifications and their groups go out, and a tap leads to a page. It decides nothing about what an alert means, that's in `rust/phone-alerts`. `app/google-services.json` names the project at Google; a debug build that isn't in it has no alerts, and a release that isn't in it isn't built. `scripts/alerts-on-phone.py` tries it on a phone.
- `page/`: shows a web page that a Fonso made, in a process of its own that ends with the page. `page/trial/` attacks it.
- `build-logic/`: the versions of Android, Java and the tools, for every module. A new module needs `plugins { id("alfonso.library") }`, its `namespace`, and a line in `settings.gradle.kts`.
- `rust/`: the core, which decides what a reply means and what is sent.

## How fast it is

One command measures the finished app on a real phone and compares it with the limits: the start, opening a chat of 10,000 messages, scrolling it, a reply that comes in word by word, the keyboard, the dock, the memory, and a minute of rest. It needs a package of its own: in the place of real computers it has a world in memory, with thirty Fonsos who never connect to anything. It's a release build in everything else, so it takes as long. Build it on a build server, with 16 GB:

```
./gradlew :app:assembleRelease -Palfonso.measured=true -Palfonso.processor=arm64-v8a -Palfonso.commit=$(git rev-parse --short=10 HEAD)
```

`adb shell getprop ro.product.cpu.abilist` says which processor the phone has: the first name counts. Cheap phones with a 64-bit processor can have a 32-bit Android all the same, `armeabi-v7a`. Then, with the phone unlocked, on the cable and in a network, and after the Play Store has finished its updates:

```
source scripts/android-env.sh
scripts/measure-app.py --apk target/gradle/app/outputs/apk/release/app-release.apk target/measured/poco
```

It takes a bit more than an hour, with the pauses in which the phone cools down. `target/measured/poco/report.md` has the limits, and is written anew after each scene. It can be stopped with Ctrl+C at any moment: the phone gets its settings back, and the same command goes on from there. On a simulated phone everything works, and no time means anything.

- **`app/src/measured/`** records the frames and takes the orders of the script. No other build has it, and `scripts/check-app.py` refuses a release that does.
- **`rust/phone-demo/src/test_world/long/`** is the world behind it. It's made when the app starts, and the phone keeps its copy of the chat as with real computers.

## Before a commit

`scripts/check.sh` runs all checks; `scripts/check.sh rust` and `scripts/check.sh app` run one half each.

Gradle accepts only libraries whose checksum is in `gradle/verification-metadata.xml`. After adding or updating one, write the new checksums and read the difference. The command starts with an empty store of downloads, because Gradle writes nothing for some files that it already has:

```
rm -rf target/gradle-checksums
GRADLE_USER_HOME=$PWD/target/gradle-checksums ./gradlew --no-daemon --write-verification-metadata sha256 build
```

What goes into the released app is also locked in `app/gradle.lockfile`, and the page with the licenses is made for exactly that. So after a change of a library, in Gradle, in `rust/Cargo.lock` or in `diagram/rust/Cargo.lock`, run the two commands below on a build server and bring back `app/gradle.lockfile`, `app/licenses-written-for.json` and `app/src/main/assets/licenses.json`. Gradle also writes a `settings-gradle.lockfile`, which locks nothing; delete it.

```
./gradlew --no-daemon --no-configuration-cache :app:dependencies --configuration releaseRuntimeClasspath --write-locks
scripts/licenses.py write
```

WebRTC brings no license text along. What is in it stands in a list of its own, for one version: `scripts/texts/webrtc/README.md`.

`scripts/check.sh` fails until the page fits, and when a license isn't in `app/allowed-licenses.txt`.

A new version of the Android plugin brings a tool, `aapt2`, that differs between macOS, Linux and Windows. Run the command on each of the three.

## A release

```
scripts/build-release.sh 12                          # on a build server, and again on a machine that shares nothing with it
scripts/compare-builds.py <one result> <the other>   # names every file, section or class that differs
scripts/check-app.py target/release/12 --release 12  # looks into the finished package
```

The number is the only argument, and it goes up by one with each release. An ordinary build always has 1, so releases begin with 2. The result lies in `target/release/12/`: the bundle for Google and the package, both unsigned, the name map of the shrinker, the symbols of the native library, and a receipt of everything that went in. Only what two machines have made byte by byte the same may be signed. `scripts/build-twice.sh 12` builds a release twice in two folders of one computer and compares both, to find a time or a folder name that got into the app.

The check compares the package with these lists. A new line in one of them is a decision and gives its reason:

| List in `app/` | What it says |
|---|---|
| `allowed-in-apk.txt` | permissions, parts that others can start, native libraries |
| `test-switches.txt` | words that only a debug build may contain |
| `allowed-addresses.txt` | every address in the package |
| `size-limits.txt` | the most bytes that each part may take |
| `last-release-formats.txt` | the formats of the files on people's phones |
| `allowed-licenses.txt` | which licenses a library may have |
