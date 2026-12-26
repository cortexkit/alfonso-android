plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.drawing"
}

// Not bridge/: a picture's file comes in, and a new one goes out. What it's for is somebody else's business.
dependencies {
    api(project(":ui"))
    // Only for longestSide(), which says how many pixels a photo may have when it's sent. It's plain Kotlin, so the library that files/ needs
    // for the camera stays outside.
    implementation(project(":files")) { exclude(group = "androidx.core") }
    implementation(project(":words")) { exclude(module = "bridge") }
    implementation(libs.androidx.activity.compose)
}
