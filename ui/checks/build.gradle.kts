plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.ui.checks"
}

// What the tests of every module with screens share. It's never in the app.
dependencies {
    api(project(":ui"))
    api(platform(libs.compose.bom))
    api(libs.compose.ui.test)
    api(libs.robolectric)
    api(libs.junit)
}
