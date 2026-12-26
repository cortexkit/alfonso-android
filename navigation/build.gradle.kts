plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.navigation"
}

dependencies {
    // The pages are named by the ids of the core.
    api(project(":bridge"))
    testImplementation(libs.junit)
    testImplementation(libs.kotlin.reflect)
}
