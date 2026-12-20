-keep class tech.fuku3d.randomdex.MainActivity { *; }
-keep class tech.fuku3d.randomdex.MainActivity$AndroidBridge { *; }
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
-keepattributes JavascriptInterface
