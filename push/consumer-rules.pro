# Firebase names these classes and works without them. They would only send statistics, so push/build.gradle.kts leaves their libraries out.
-dontwarn com.google.firebase.analytics.connector.**
-dontwarn com.google.android.datatransport.runtime.**
-dontwarn com.google.android.datatransport.cct.**
