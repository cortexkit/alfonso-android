# WebRTC's native code finds its Java classes, their methods and their fields by name, and the library brings no rules of its
# own. Without these, the shrinker of the released app takes away what only native code uses, and the first call crashes.
-keep class org.webrtc.** { *; }

# The part that connects the two sides. Native code calls it as soon as the library is loaded. Only what is marked for that is
# kept: another method in there mentions a class that the package lacks, and the shrinker refuses to build an app with it.
-keepclasseswithmembers class org.jni_zero.** { @org.jni_zero.CalledByNative <methods>; }
