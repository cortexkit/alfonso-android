plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.home"
}

dependencies {
    api(project(":bridge"))
    api(project(":navigation"))
    api(project(":ui"))
    implementation(project(":design"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
}
