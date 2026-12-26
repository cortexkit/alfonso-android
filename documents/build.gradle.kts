plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.documents"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":viewer"))
    implementation(project(":words"))
    implementation(project(":written"))
    implementation(libs.androidx.activity.compose)
}
