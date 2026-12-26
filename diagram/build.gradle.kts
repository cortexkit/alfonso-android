plugins {
    id("alfonso.rust-library")
}

rustLibrary {
    workspace = layout.projectDirectory.dir("rust")
    crate = "alfonso-diagram-jni"
    library = "alfonso_diagram"
    cargoTarget = rootProject.layout.projectDirectory.dir("target/diagram")
}

android {
    namespace = "io.cortexkit.alfonso.diagram"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
    }
    testOptions {
        // Loading a library is something that Java wants to be told about.
        unitTests.all { test -> test.jvmArgs("--enable-native-access=ALL-UNNAMED") }
    }
}

dependencies {
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
