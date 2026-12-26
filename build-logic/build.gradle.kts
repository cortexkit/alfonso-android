plugins {
    `kotlin-dsl`
}

// Beside the output of the app: only target/ survives on a build server.
layout.buildDirectory = rootDir.resolve("../target/gradle/build-logic")

dependencies {
    implementation(libs.android.gradle.plugin)
    // The Android plugin compiles Kotlin itself, with the version it finds here.
    implementation(libs.kotlin.gradle.plugin)
    implementation(libs.compose.gradle.plugin)
}
