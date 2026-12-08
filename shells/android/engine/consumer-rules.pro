# JNA binds the engine's C functions by reflection, so R8 must keep JNA's
# classes and the generated bindings that extend them.
-dontwarn java.awt.**
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-keep class com.craigsloggett.synchronous.engine.** { *; }
