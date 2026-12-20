plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "tech.fuku3d.randomdex"
    compileSdk = 35

    defaultConfig {
        applicationId = "tech.fuku3d.randomdex"
        minSdk = 24
        targetSdk = 35
        versionCode = 200
        versionName = "2.0.0"
    }

    val ksPath = System.getenv("ANDROID_KEYSTORE_PATH")
    val ksPass = System.getenv("ANDROID_KEYSTORE_PASS")
    val ksAlias = System.getenv("ANDROID_KEY_ALIAS")
    val kPass = System.getenv("ANDROID_KEY_PASS")

    signingConfigs {
        if (!ksPath.isNullOrBlank() && !ksPass.isNullOrBlank() && !ksAlias.isNullOrBlank()) {
            create("release") {
                storeFile = file(ksPath)
                storePassword = ksPass
                keyAlias = ksAlias
                keyPassword = if (!kPass.isNullOrBlank()) kPass else ksPass
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            isShrinkResources = false
            val releaseSign = signingConfigs.findByName("release")
            if (releaseSign != null) {
                signingConfig = releaseSign
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    androidResources {
        noCompress += listOf("wasm", "json")
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.webkit:webkit:1.12.1")
}
