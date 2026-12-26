# Worker guide: alfonso-android

This is an Android app: Kotlin for the screens, Rust for the core. The weakest phone that counts has 3 GB of memory and slow storage, so speed is part of every task.

## Building and testing

- **In each Bash shell:** `source scripts/android-env.sh`. It sets Java 21, the SDK and the NDK. Never install or update SDK packages yourself; name what is missing in your report.
- **Build Android on a build server:** `runon: "linux,4c,8gb,net"` for the whole app, for example with `source scripts/android-env.sh && ./gradlew :app:assembleDebug`. **For the tests of one or two modules `linux,2c,4gb,net` is enough** and finds room much sooner: nine of ten jobs never used more than 6 GB. The two servers hold about 15 jobs each for the whole fleet, so one worker has **one** job in the line at a time, with everything in it that you need next: compile, the tests of your modules, the new pictures. Always ask for `net`: a job without it can land on a machine that has no Android tools. If a job says that `JAVA_HOME` or the SDK is missing, send it once more. The servers have no emulator, so tests on a phone run on this computer.
- **A release build needs more:** `runon: "linux,4c,16gb,net"` and about 15 minutes for each processor, because the whole library is put together in one piece. The debug build doesn't do that.
- **Each process that runs the tests of a module takes up to 3 GB.** For several modules in one job: `export GRADLE_OPTS=-Dorg.gradle.workers.max=2` with 8 GB, `3` with 14 GB. More of them at once only wait for memory: the last line of a job then says "the job waited for memory during 70% of its run", and it takes several times as long.
- **Rust checks and tests: `runon: "linux,4c,8gb"`, never with `net`.** Crates and Git dependencies are there already. Ask for more only when a build has really needed it: the last line of a job says what it used. Large requests wait much longer than small ones.
- **Write everything first, and test then.** The servers are shared by many repositories and are full most of the day, so a job can wait half an hour. One narrow run (`cargo test -p <crate> <filter>`) for what you changed, and one of clippy for the crates you touched. If you aren't sure that it compiles, let `cargo check` come first in the same job. Repair everything that a red run names before you run it again. No run "to be sure", no whole workspace, and end every job whose result you don't need any more.
- **Rust lives in `rust/`,** one workspace. `cd rust && cargo test -p <crate>` tests one crate, without Android. `scripts/check.sh` at the top runs everything that has to be right before a commit lands; the parent runs it.
- **Build output goes below `target/`,** for Gradle and Cargo alike. The build servers keep only that folder.
- **Run only the tests for what you changed,** with a filter, plus the compile check of the modules you touched. The engineering agent that gave you the task ("the parent" below) runs the full suites once over several deliveries, at night.
- **The emulator shows that something works. It never proves speed.** Don't write a time from the emulator into a report as a result.
- **Use only the emulator or phone your task names.** Start your own emulator with its own port, and stop it when the batch of tests ends. This computer is shared.
- **Never connect a running app to a real computer** (the app's pairing step) or sign it in to an account, unless your task names that computer or account. A paired app shows and answers a real person's questions.

## Code rules

- **Meaning lives in Rust, looks live in Kotlin.** Kotlin decides no rule about what a reply means, when to read again, or what may be sent twice.
- **Nothing slow on the main thread:** no file, no database, no parsing, no text measuring for a list.
- **Tests count work, not time.** "One new message measures one row" stays true on every computer. A time limit doesn't.
- Hand-written files stay under 5,000 lines. A screen module never depends on another screen module.
- **Comments say why,** for an engineer who has never seen the task. No task ids, no names of reviews.
- **Words on the screen:** "Fonso", never "agent"; "chat", never "session"; "the computer" or its name, never one system's name. Don't invent sentences: use those in your brief, or ask.
- **No private data in fixtures.** Names, texts and addresses are invented.
- **No key and no password** in the repository. `app/google-services.json` isn't one: every installed app has these values, and Google takes them only from the app with our certificate.

## Between Rust and Kotlin

- **When you change a type, a comment or a `Debug` that Kotlin sees,** run `scripts/mirror.sh`: anything that `rust/phone-core/src/kotlin.rs` reaches, in whichever crate. `scripts/check.sh` fails without it. Never edit a `generated` folder by hand.
- **On a build server,** and it brings back one file: `scripts/mirror.sh --pack` with `runon: "linux,2c,4gb,net"` and `return_paths: ["target/mirror.tgz"]`. Then here `scripts/mirror.sh --unpack`, which compiles nothing, and commit all of it with your change.
- **When it stops,** it names what it needs: a name for a member without one, or a rule for a type that it doesn't know. Both are lines in `rust/phone-mirror/src/choices.rs`. A new crate also goes into `rust/phone-bytes/Cargo.toml`.
- **By hand, and Kotlin's compiler says where:** a line in `Keep.kt` for a new command, in `Keep.kt` and `Opened.kt` for a new page. Only a page that comes in steps of its own sort needs a class in `Merged.kt`, and its name in `MERGED`.
- Then `:bridge:testDebugUnitTest`. It sends random values of every type through both sides. What a screen gets is told in `bridge-for-screens.md`, which isn't in the repository: ask whoever gave you the task.

## Delivery

- A bug fix gets one test that fails without the fix. Feature work needs no planted breaks.
- Commit each finished part to your task branch. Never push.
- Internal notes go to `.cortexkit/internal-docs/` and stay uncommitted.
- Before you deliver: stop every process and emulator you started, and name the exact commands you ran with their last lines.

## Without asking

- Add test-only seams that don't change what ships.
- Regenerate Gradle's dependency checksums when the brief itself adds a library. The lock of the released app and the page with the licenses then have to be made anew, too; `README.md`, "Before a commit", has the two commands.

Ask the parent before you add a library, change wording, change the border between Rust and Kotlin, loosen a test, or touch files outside your task.
