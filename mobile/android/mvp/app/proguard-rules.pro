# R8 keep rules for the demo release build (isMinifyEnabled = true, signed with the debug key).
#
# The UniFFI-generated Kotlin calls the Rust core through JNA: UniffiLib is a JNA dynamic proxy
# (com.sun.jna.Native.load), method names map to native symbols by name, and RustBuffer / call
# status are JNA Structures read reflectively. Without these keeps R8 renames the proxy methods
# and strips the Structure fields, and the app fails at the first core call.
-keep class uniffi.factkeep_mobile_uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.Structure { *; }
-keepclassmembers class * implements com.sun.jna.Library { *; }
-keepclassmembers class * implements com.sun.jna.Callback { *; }
-keepattributes *Annotation*, Signature, InnerClasses, EnclosingMethod
# JNA references desktop-only classes it never loads on Android.
-dontwarn java.awt.**
-dontwarn javax.swing.**
-dontwarn com.sun.jna.**
