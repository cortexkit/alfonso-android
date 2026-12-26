// A module that brings a Rust library along. It says which one with `rustLibrary { }`, see RustLibrary in CargoBuild.kt.
//
//   -Palfonso.processor=arm64-v8a   builds for one processor type only, which is quicker
import com.android.build.api.variant.LibraryAndroidComponentsExtension

plugins {
    id("alfonso.library")
}

val rust = extensions.create<RustLibrary>("rustLibrary")

fun CargoBuild.common() {
    // Everything that can be compiled into the library. The tests of the crates and their samples can't.
    sources.from(rust.workspace.asFileTree.matching { exclude("**/tests/**", "**/fixtures/**", "**/*.md", "**/*.py") })
    workspace = rust.workspace
    crate = rust.crate
    library = rust.library
    // Or where a build server keeps what it has compiled ahead of time.
    val ofTheServer = providers.environmentVariable("CARGO_TARGET_DIR").flatMap { place -> rust.workspace.dir(place) }
    cargoTarget = ofTheServer.orElse(rust.cargoTarget)
}

extensions.configure<LibraryAndroidComponentsExtension> {
    onVariants { variant ->
        val isDebug = variant.buildType == "debug"
        val build = tasks.register<CargoBuild>("build${variant.name.replaceFirstChar(Char::uppercase)}Rust") {
            description = "Builds the Rust library for the ${variant.name} app."
            common()
            processors = providers.chosenProcessors(PHONES)
            features = if (isDebug) rust.debugFeatures else rust.releaseFeatures
            profile = if (isDebug) "app-debug" else "release"
            ndkVersion = NDK
            sdk = sdkComponents.sdkDirectory
            output = layout.buildDirectory.dir("rust/${variant.name}")
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(build, CargoBuild::output)
    }
}

// The same library for the computer that builds. So the tests run the real one in an ordinary Java program.
val forTests = tasks.register<CargoBuild>("buildRustForTests") {
    description = "Builds the Rust library for the tests on this computer."
    common()
    processors = emptyList<String>()
    features = rust.testFeatures
    profile = "dev"
    output = layout.buildDirectory.dir("rust/tests")
}

tasks.withType<Test>().configureEach {
    val folder = forTests.flatMap { it.output }
    inputs.files(folder).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgumentProviders.add { listOf("-Djava.library.path=${folder.get().asFile}") }
}

// Other modules run the same core in their tests, for example to get one of every row.
configurations.consumable("rustForTests") {
    outgoing.artifact(forTests.flatMap { it.output })
}
