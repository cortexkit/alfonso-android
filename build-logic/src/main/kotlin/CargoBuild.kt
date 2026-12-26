import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.provider.ListProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.Optional
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import java.io.File
import javax.inject.Inject

/** A processor type by Android's name, by Rust's name, and by that of the compiler in the NDK. */
private enum class Processor(val android: String, val rust: String, val clang: String) {
    ARM64("arm64-v8a", "aarch64-linux-android", "aarch64-linux-android"),
    ARM32("armeabi-v7a", "armv7-linux-androideabi", "armv7a-linux-androideabi"),
    X86_64("x86_64", "x86_64-linux-android", "x86_64-linux-android"),
}

/**
 * What a module says about the Rust library that it brings along. The plugin `alfonso.rust-library` builds it, for the app and
 * for the tests on this computer.
 */
interface RustLibrary {
    /** The folder with the `Cargo.toml` of the whole workspace. */
    val workspace: DirectoryProperty

    /** The crate that Java calls. */
    val crate: Property<String>

    /** The name of the library, as `System.loadLibrary` takes it. */
    val library: Property<String>

    /** Where Cargo builds on a computer that has no `CARGO_TARGET_DIR`. The same as in `.cargo/config.toml` of the workspace. */
    val cargoTarget: DirectoryProperty

    /** The features of the crate in the released app. */
    val releaseFeatures: ListProperty<String>
    val debugFeatures: ListProperty<String>
    val testFeatures: ListProperty<String>
}

/**
 * Builds a Rust library of the app. Its inputs are the Rust files and what is compiled into them, so a change in Kotlin
 * doesn't start Cargo at all. After a change in Rust, Cargo itself knows what to build.
 */
abstract class CargoBuild : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    /** By Android's names. Empty for the computer that builds, which is what the tests need. */
    @get:Input
    abstract val processors: ListProperty<String>

    @get:Input
    abstract val crate: Property<String>

    @get:Input
    abstract val library: Property<String>

    @get:Input
    abstract val features: ListProperty<String>

    /** A profile of the workspace's Cargo.toml. */
    @get:Input
    abstract val profile: Property<String>

    @get:Input
    @get:Optional
    abstract val ndkVersion: Property<String>

    @get:Internal
    abstract val sdk: DirectoryProperty

    @get:Internal
    abstract val workspace: DirectoryProperty

    /** Where Cargo builds. */
    @get:Internal
    abstract val cargoTarget: DirectoryProperty

    /** One folder with a library for each processor type, as Android wants it. For the tests only the library. */
    @get:OutputDirectory
    abstract val output: DirectoryProperty

    @get:Inject
    abstract val exec: ExecOperations

    @get:Inject
    abstract val files: FileSystemOperations

    @TaskAction
    fun build() {
        files.delete { delete(output) }
        if (processors.get().isEmpty()) {
            cargo(emptyList(), emptyMap())
            return copy("", System.mapLibraryName(library.get()), "")
        }
        val bin = compilers()
        for (name in processors.get()) {
            val processor = Processor.entries.find { it.android == name } ?: throw GradleException("no such processor type: $name")
            cargo(listOf("--target", processor.rust), environment(processor, bin))
            copy("${processor.rust}/", "lib${library.get()}.so", processor.android)
        }
    }

    private fun cargo(target: List<String>, environment: Map<String, String>) {
        val list = features.get().joinToString(",")
        exec.exec {
            workingDir(workspace)
            environment(environment)
            commandLine(listOf("cargo", "build", "--locked", "--package", crate.get(), "--lib", "--profile", profile.get(), "--no-default-features", "--features", list, "--target-dir", "${cargoTarget.get()}") + target)
        }
    }

    private fun copy(target: String, library: String, into: String) {
        // Cargo calls the folder of its first profile otherwise than the profile.
        val folder = if (profile.get() == "dev") "debug" else profile.get()
        val built = cargoTarget.file("$target$folder/$library").get().asFile
        if (!built.exists()) throw GradleException("Cargo has built no $built")
        files.copy {
            from(built)
            into(output.dir(into.ifEmpty { "." }))
        }
    }

    private fun compilers(): File {
        val ndk = System.getenv("ANDROID_NDK_HOME")?.let(::File) ?: sdk.get().asFile.resolve("ndk/${ndkVersion.get()}")
        val computers = ndk.resolve("toolchains/llvm/prebuilt").listFiles().orEmpty().filter { it.isDirectory }
        return computers.singleOrNull()?.resolve("bin") ?: throw GradleException("there is no NDK ${ndkVersion.get()} at $ndk")
    }

    /** SQLite and the encryption are written in C, so Cargo needs the compiler for that, too. */
    private fun environment(processor: Processor, bin: File): Map<String, String> {
        val clang = bin.resolve("${processor.clang}$OLDEST_ANDROID-clang").path
        val name = processor.rust.replace('-', '_')
        return mapOf(
            "CARGO_TARGET_${name.uppercase()}_LINKER" to clang,
            // Phones with Android 15 and newer can have pages of 16 KB, and load no library that is laid out for smaller
            // ones. This NDK does it by itself. It's said here all the same, because the app would only crash there.
            //
            // Functions of the same bytes are kept once. The library of phone-jni had 600 KB of such copies, made for types that look
            // alike in memory. A crash report can therefore name another function than the one that ran, if both do exactly the same.
            // The linker never joins two functions that have something to clean up when a panic runs through them. The compiler's
            // pass `mergefunc` does that, too.
            "CARGO_TARGET_${name.uppercase()}_RUSTFLAGS" to "-Clink-arg=-Wl,-z,max-page-size=16384 -Clink-arg=-Wl,--icf=all -Cpasses=mergefunc",
            "CC_$name" to clang,
            "CXX_$name" to "$clang++",
            "AR_$name" to bin.resolve("llvm-ar").path,
            "ANDROID_NDK_HOME" to bin.resolve("../../../../..").canonicalPath,
        )
    }
}
