plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.ui.things"
}

// The one place that knows both the types of the core and the parts of the screens: what the core calls a Fonso or a computer, as a
// part wants to have it. So no area has to do it by itself.
dependencies {
    api(project(":ui"))
    api(project(":words"))
}
