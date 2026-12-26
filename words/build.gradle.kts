plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.words"
}

// The Rust library as it's built for the tests of bridge/: it makes an example of every row, and each of them has to get its words.
val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }

dependencies {
    // The codes are its types, so whoever asks for words needs them, too.
    api(project(":bridge"))
    rust(project(path = ":bridge", configuration = "rustForTests"))
    testImplementation(libs.junit)
    testImplementation(libs.flatbuffers)
}

tasks.withType<Test>().configureEach {
    val library: FileCollection = files(rustFolder)
    val list = layout.projectDirectory.file("from-the-iphone.json")
    val sentences = layout.projectDirectory.file("src/main/res/values/strings.xml")
    val written = layout.buildDirectory.dir("written")
    outputs.dir(written).withPropertyName("written")
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(list, sentences).withPropertyName("sentences").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    jvmArgumentProviders.add {
        listOf(
            "-Djava.library.path=${library.singleFile}",
            "-Dalfonso.list=${list.asFile}",
            "-Dalfonso.sentences=${sentences.asFile}",
            "-Dalfonso.written=${written.get().asFile}",
        )
    }
}
