plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    alfonsoModule()
    buildFeatures { compose = true }
    defaultConfig {
        targetSdk = TARGET_ANDROID
        ndk { abiFilters += providers.chosenProcessors(PHONES) }
    }
    buildTypes {
        release {
            // The names of the functions are taken out of the app and kept beside it, in outputs/native-debug-symbols. Without
            // them nobody can read a crash report of the native code.
            ndk { debugSymbolLevel = "FULL" }
        }
    }
}

composeCompiler {
    // As in alfonso.screens.gradle.kts.
    stabilityConfigurationFiles.add(rootProject.layout.projectDirectory.file("ui/never-changes.conf"))
}
