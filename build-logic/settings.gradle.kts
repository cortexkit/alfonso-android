dependencyResolutionManagement {
    repositories {
        google()
        // Google's copy of Maven Central, asked first: Maven Central itself shuts out a build server that asks too often. The checksums
        // in gradle/verification-metadata.xml hold for both, and what the copy lacks still comes from Maven Central.
        maven("https://maven-central-eu.storage-download.googleapis.com/maven2/")
        mavenCentral()
        gradlePluginPortal()
    }
    versionCatalogs {
        create("libs") { from(files("../gradle/libs.versions.toml")) }
    }
}

rootProject.name = "build-logic"
