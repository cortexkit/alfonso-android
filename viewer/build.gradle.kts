plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.viewer"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    buildFeatures {
        // For the border to the process that reads PDFs.
        aidl = true
    }
    // Made by samples/make.py. The tests read them, and so does the debug app.
    sourceSets.getByName("androidTest").assets.directories.add("samples/files")
}

dependencies {
    implementation(project(":design"))
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
