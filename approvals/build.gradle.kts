plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.approvals"
}

// The Rust library as it's built for the tests of bridge/: it makes the pages of the recorded cards, with the rules of the app.
val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
    rust(project(path = ":bridge", configuration = "rustForTests"))
    testImplementation(libs.flatbuffers)
}

tasks.withType<Test>().configureEach {
    val library: FileCollection = files(rustFolder)
    val crates = rootProject.layout.projectDirectory.dir("rust")
    // This crate comes from the repository of the shared rules, and only Cargo knows where it has put it.
    val signed = providers.exec { commandLine(rootProject.file("scripts/crate-folder.sh").path, "phone-signed") }.standardOutput.asText
    val cards = files(crates.dir("phone-approval/fixtures"), signed.map { "${it.trim()}/fixtures" }, crates.dir("phone-demo/world"))
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(cards).withPropertyName("cards").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgumentProviders.add { listOf("-Djava.library.path=${library.singleFile}", "-Dalfonso.cards=${cards.joinToString(File.pathSeparator)}") }
}
