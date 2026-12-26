plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.scan"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
}

dependencies {
    implementation(libs.androidx.lifecycle.runtime)
    implementation(libs.camerax.core)
    implementation(libs.camerax.camera2)
    implementation(libs.camerax.lifecycle)
    implementation(libs.camerax.view) {
        // Only the recording of films uses it, and nobody records any here. It would ask for a permission of its own.
        exclude(group = "androidx.media3")
    }
    implementation(libs.zxing.core)
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
