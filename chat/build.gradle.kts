plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.chat"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":diagram"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(project(":written"))
}
