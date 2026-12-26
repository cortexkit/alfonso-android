plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.permissions"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
}
