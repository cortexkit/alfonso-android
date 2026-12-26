plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.writing"
}

dependencies {
    api(project(":bridge"))
    api(project(":exchange"))
    api(project(":ui"))
    api(project(":voice"))
    implementation(project(":drawing"))
    implementation(project(":scan"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
}
