plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.written"
}

// The library that lays diagrams out, as it's built for the tests of diagram/. So the pictures here have real ones.
val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }

dependencies {
    api(project(":bridge"))
    api(project(":diagram"))
    api(project(":ui"))
    implementation(project(":design"))
    implementation(project(":words"))
    // The button "back", which ends a marking.
    implementation(libs.androidx.activity.compose)
    rust(project(path = ":diagram", configuration = "rustForTests"))
}

tasks.withType<Test>().configureEach {
    val library: FileCollection = files(rustFolder)
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgumentProviders.add { listOf("-Djava.library.path=${library.singleFile}") }
}
