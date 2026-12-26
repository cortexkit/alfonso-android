plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.step"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(project(":written"))
}

// The pages of all tools, as the core makes them. Its own test writes the file, and the tests here draw every one.
tasks.withType<Test>().configureEach {
    val pages = rootProject.layout.projectDirectory.file("rust/phone-display/fixtures/pages-of-the-tools.txt")
    inputs.file(pages).withPropertyName("pages").withPathSensitivity(PathSensitivity.RELATIVE)
    systemProperty("alfonso.pages", pages.asFile.path)
}
