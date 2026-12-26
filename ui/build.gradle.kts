plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.ui"
}

dependencies {
    api(project(":design"))
    // The sentences and the ages. The types of the Rust core, which words/ brings along from bridge/, stay outside: a button or a row must not know what it's used for.
    implementation(project(":words")) { exclude(module = "bridge") }
    // The button "back", which closes a sheet, and the window of a field for a secret.
    implementation(libs.androidx.activity.compose)
}
