plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.sheets"
    defaultConfig {
        consumerProguardFiles("consumer-rules.pro")
    }
    testOptions {
        // Off a phone, every Android class throws when it is touched. The tests make the exceptions of Android's libraries, and those
        // touch some.
        unitTests.isReturnDefaultValues = true
    }
    // The samples of the recovery key's file that Rust's tests use, too.
    sourceSets.named("test") { resources.directories.add("../rust/phone-recovery/fixtures") }
}

// The compiler of this build, for the test that shows what other modules can't write (NobodySaysVerifiedTest).
val compiler = configurations.dependencyScope("compiler")
val compilerFiles = configurations.resolvable("compilerFiles") { extendsFrom(compiler.get()) }

tasks.withType<Test>().configureEach {
    val files: FileCollection = files(compilerFiles)
    inputs.files(files).withPropertyName("compiler").withNormalizer(ClasspathNormalizer::class)
    jvmArgumentProviders.add { listOf("-Dalfonso.compiler=${files.asPath}") }
}

/** Only an app that keeps passkeys itself needs this library, and it asks for permissions of its own. */
fun ExternalModuleDependency.withoutBiometric() {
    exclude(group = "androidx.biometric", module = "biometric")
}

dependencies {
    compiler(libs.kotlin.compiler)
    // Whoever makes the pages gives them the core.
    api(project(":bridge"))
    implementation(project(":words"))
    // It writes and reads the files that a person chooses in Android's dialogs. Without its libraries: only a few classes of it are used
    // here, and none of those needs them. The app brings them all. With them, the tests of this module alone would load an older version of
    // a library than the app has.
    implementation(project(":exchange")) { isTransitive = false }
    // Google's services are the only way to a passkey and to a Google account on Android 10 to 13.
    implementation(libs.androidx.credentials) { withoutBiometric() }
    implementation(libs.androidx.credentials.play) { withoutBiometric() }
    implementation(libs.googleid) { withoutBiometric() }
    testImplementation(libs.junit)
}
