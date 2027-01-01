import java.io.File
import java.util.Properties
import org.gradle.api.GradleException
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

// ---------------------------------------------------------------------------------------------
// Release signing (R22). Nothing secret lives in the repo. The release build uses a REAL owner
// key when all four values are present, from environment variables (each wins over the file) or
// from the untracked mobile/android/mvp/keystore.properties:
//   FACTKEEP_ANDROID_KEYSTORE_FILE     / storeFile       absolute, or relative to mobile/android/mvp/
//   FACTKEEP_ANDROID_KEYSTORE_PASSWORD / storePassword
//   FACTKEEP_ANDROID_KEY_ALIAS         / keyAlias
//   FACTKEEP_ANDROID_KEY_PASSWORD      / keyPassword
// With none of them, release falls back to the ANDROID DEBUG KEY: DRY-RUN ONLY, NOT store-ready.
// A partial configuration fails the build instead of silently shipping a debug-signed artifact.
// Owner steps (keytool / Play App Signing / keystore.properties) are in RELEASE.md.
// ---------------------------------------------------------------------------------------------
val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties().apply {
    if (keystorePropertiesFile.isFile) {
        keystorePropertiesFile.inputStream().use { load(it) }
    }
}

fun releaseSetting(envName: String, propertyName: String): String? =
    (System.getenv(envName) ?: keystoreProperties.getProperty(propertyName))
        ?.trim()
        ?.takeIf { it.isNotEmpty() }

val releaseStoreFile = releaseSetting("FACTKEEP_ANDROID_KEYSTORE_FILE", "storeFile")
val releaseStorePassword = releaseSetting("FACTKEEP_ANDROID_KEYSTORE_PASSWORD", "storePassword")
val releaseKeyAlias = releaseSetting("FACTKEEP_ANDROID_KEY_ALIAS", "keyAlias")
val releaseKeyPassword = releaseSetting("FACTKEEP_ANDROID_KEY_PASSWORD", "keyPassword")
val releaseSigningParts = listOf(
    "FACTKEEP_ANDROID_KEYSTORE_FILE (storeFile)" to releaseStoreFile,
    "FACTKEEP_ANDROID_KEYSTORE_PASSWORD (storePassword)" to releaseStorePassword,
    "FACTKEEP_ANDROID_KEY_ALIAS (keyAlias)" to releaseKeyAlias,
    "FACTKEEP_ANDROID_KEY_PASSWORD (keyPassword)" to releaseKeyPassword,
)
val missingReleaseSigning = releaseSigningParts.filter { it.second == null }.map { it.first }
val releaseKeystoreFile: File? = releaseStoreFile?.let { raw ->
    val f = File(raw)
    if (f.isAbsolute) f else rootProject.file(raw)
}
val hasOwnerReleaseSigning = missingReleaseSigning.isEmpty()

if (hasOwnerReleaseSigning) {
    if (releaseKeystoreFile == null || !releaseKeystoreFile.isFile) {
        throw GradleException(
            "[factkeep] Release signing: keystore file not found: ${releaseKeystoreFile ?: "(null)"}. " +
                "Check FACTKEEP_ANDROID_KEYSTORE_FILE / keystore.properties storeFile (relative paths " +
                "resolve against mobile/android/mvp/). See RELEASE.md.",
        )
    }
} else if (missingReleaseSigning.size < releaseSigningParts.size) {
    throw GradleException(
        "[factkeep] Release signing is only partly configured; missing: ${missingReleaseSigning.joinToString(", ")}. " +
            "Set all four FACTKEEP_ANDROID_* env vars (or all four keys in mobile/android/mvp/keystore.properties), " +
            "or leave all four unset for a dry-run build signed with the debug key. See RELEASE.md.",
    )
}

// Loud, task-aware summary: quiet for debug/test runs, a warning banner for release/bundle/signingReport.
val releaseRequested = gradle.startParameter.taskNames.any { name ->
    val n = name.lowercase()
    n.contains("release") || n.contains("bundle") || n.contains("signingreport")
}
if (releaseRequested) {
    if (hasOwnerReleaseSigning) {
        logger.lifecycle("[factkeep] Release signing: OWNER key alias '${releaseKeyAlias}' from ${releaseKeystoreFile?.name} — real release signing.")
    } else {
        logger.warn("")
        logger.warn("==================================================================================================")
        logger.warn("[factkeep] RELEASE SIGNING FALLBACK: no FACTKEEP_ANDROID_KEYSTORE_* env vars and no")
        logger.warn("[factkeep] mobile/android/mvp/keystore.properties. The release build is signed with the")
        logger.warn("[factkeep] ANDROID DEBUG KEY -> DRY-RUN ONLY, NOT STORE-READY. Do NOT upload this AAB/APK.")
        logger.warn("[factkeep] Configure the owner key per mobile/android/mvp/RELEASE.md before a store release.")
        logger.warn("==================================================================================================")
        logger.warn("")
    }
}

android {
    namespace = "dev.factkeep.mobile.mvp"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.factkeep.mobile.mvp"
        minSdk = 26
        targetSdk = 36
        // R22 release candidate. The owner sets the final store version here (and in the Play
        // Console / CHANGELOG) when the store release is cut; see RELEASE.md "Versioning".
        versionCode = 2
        versionName = "0.2.0-web"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        if (hasOwnerReleaseSigning) {
            create("release") {
                storeFile = releaseKeystoreFile
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        release {
            // R8 minification + resource shrinking (keep rules in proguard-rules.pro, reviewed for
            // UniFFI/JNA). Signing: the owner's release key when configured; otherwise the ANDROID
            // DEBUG KEY -> DRY-RUN ONLY, NOT store-ready (banner printed for release tasks).
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.getByName(if (hasOwnerReleaseSigning) "release" else "debug")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        // Debug-only Design Gallery entry (MainActivity checks BuildConfig.DEBUG + the gallery extra).
        buildConfig = true
    }

    sourceSets {
        getByName("main") {
            // UniFFI-generated Kotlin for the shared core lives in mobile/uniffi (one home, no copy).
            java.srcDir("../../../uniffi/generated/kotlin")
            // Native libraries built by scripts/build-rust.sh. A `target` folder is used so build
            // outputs (which embed build-machine paths) never enter the source tree or the repo scanner.
            jniLibs.srcDir("target/jniLibs")
        }
    }

    testOptions {
        unitTests.all {
            // JVM unit tests load the host (macOS) UniFFI dylib through JNA, so the real Rust core is
            // exercised on the JVM too; Android packages the .so files from target/jniLibs instead.
            it.systemProperty("jna.library.path", file("../../../uniffi/target/release").absolutePath)
        }
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.lifecycle.viewmodel.ktx)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui.tooling.preview)
    debugImplementation(libs.androidx.compose.ui.tooling)

    // UniFFI-generated Kotlin bindings call the Rust core through JNA; the AAR adds libjnidispatch.so
    // for arm64-v8a, armeabi-v7a and x86_64.
    implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")

    testImplementation(libs.junit)
    testImplementation(libs.org.json)
    // The desktop JNA jar lets plain JVM unit tests load the host dylib and run the real Rust core.
    testImplementation("net.java.dev.jna:jna:${libs.versions.jna.get()}")

    // Instrumented Compose UI tests, run on a device/emulator (`:app:connectedDebugAndroidTest`).
    androidTestImplementation(libs.junit)
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
