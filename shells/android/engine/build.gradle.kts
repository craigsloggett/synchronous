import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "com.craigsloggett.synchronous.engine"
    compileSdk {
        version = release(37)
    }
    ndkVersion = libs.versions.ndk.get()

    defaultConfig {
        minSdk = 31
        consumerProguardFiles("consumer-rules.pro")
    }
}

dependencies {
    api(libs.jna) {
        artifact {
            type = "aar"
        }
    }
}

val repositoryRoot: Directory = layout.projectDirectory.dir("../../..")
val cargoCommand: Provider<String> = providers.gradleProperty("synchronous.cargo").orElse("cargo")

androidComponents.onVariants { variant ->
    val suffix = variant.name.replaceFirstChar { it.uppercase() }

    val cargoNdk = tasks.register<CargoNdk>("cargoNdk$suffix") {
        workspace = repositoryRoot
        cargo = cargoCommand
        ndk = androidComponents.sdkComponents.ndkDirectory
        abis = listOf("arm64-v8a", "x86_64")
        apiLevel = variant.minSdk.apiLevel
        release = variant.buildType == "release"
    }
    variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, CargoNdk::jniLibs)

    val uniffiKotlin = tasks.register<UniffiKotlin>("uniffiKotlin$suffix") {
        workspace = repositoryRoot
        cargo = cargoCommand
        library = cargoNdk.flatMap { it.jniLibs.file("arm64-v8a/libsynchronous.so") }
    }
    variant.sources.kotlin?.addGeneratedSourceDirectory(uniffiKotlin, UniffiKotlin::sources)
}

@UntrackedTask(because = "Cargo tracks the Rust sources and rebuilds only what changed")
abstract class CargoNdk : DefaultTask() {
    @get:Internal abstract val workspace: DirectoryProperty

    @get:Internal abstract val cargo: Property<String>

    @get:Internal abstract val ndk: DirectoryProperty

    @get:Internal abstract val abis: ListProperty<String>

    @get:Internal abstract val apiLevel: Property<Int>

    @get:Internal abstract val release: Property<Boolean>

    @get:OutputDirectory abstract val jniLibs: DirectoryProperty

    @get:Inject abstract val exec: ExecOperations

    @TaskAction
    fun build() {
        val targets = abis.get().flatMap { listOf("-t", it) }
        val output = listOf("-P", apiLevel.get().toString(), "-o", jniLibs.get().asFile.path)
        val build = listOf("build", "--package", "ffi", "--lib", "--locked")
        val profile = if (release.get()) listOf("--release") else emptyList()

        exec.exec {
            workingDir = workspace.get().asFile
            environment("ANDROID_NDK_HOME", ndk.get().asFile.path)
            commandLine(listOf(cargo.get(), "ndk") + targets + output + build + profile)
        }
    }
}

@UntrackedTask(because = "uniffi-bindgen reads uniffi.toml as well as the library, and Cargo rebuilds it when needed")
abstract class UniffiKotlin : DefaultTask() {
    @get:Internal abstract val workspace: DirectoryProperty

    @get:Internal abstract val cargo: Property<String>

    @get:InputFile abstract val library: RegularFileProperty

    @get:OutputDirectory abstract val sources: DirectoryProperty

    @get:Inject abstract val exec: ExecOperations

    @get:Inject abstract val files: FileSystemOperations

    @TaskAction
    fun generate() {
        files.delete { delete(sources) }

        val bindgen = listOf(cargo.get(), "run", "--package", "uniffi-bindgen", "--release", "--locked", "--quiet", "--")
        val generate = listOf("generate", "--library", library.get().asFile.path, "--language", "kotlin", "--no-format")
        val output = listOf("--out-dir", sources.get().asFile.path)

        exec.exec {
            workingDir = workspace.get().asFile
            commandLine(bindgen + generate + output)
        }
    }
}
