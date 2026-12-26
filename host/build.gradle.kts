plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.host"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    testOptions {
        // Off a phone, every Android class throws when it is touched. The tests of the
        // keys throw Android's own exception for a lost key, so they must be able to make one.
        unitTests.isReturnDefaultValues = true
    }
}

dependencies {
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
