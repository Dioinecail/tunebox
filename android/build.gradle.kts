// These versions belong together: Kotlin 1.9.24 goes with Compose compiler 1.5.14,
// and Gradle 8.0 with Android plugin 8.1 builds against Android 14 (API 34).
plugins {
    id("com.android.application") version "8.1.4" apply false
    id("org.jetbrains.kotlin.android") version "1.9.24" apply false
}
