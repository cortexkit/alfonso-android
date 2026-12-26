# Source this file before running Gradle, Cargo for Android, adb or the emulator.
# It names the Java, SDK and NDK versions this repository builds with, so that a
# build on a laptop and one on a build server use the same ones.

export ANDROID_NDK_VERSION=29.0.14206865

if [ -z "${ANDROID_HOME:-}" ]; then
  if [ "$(uname)" = Darwin ]; then
    ANDROID_HOME="$HOME/Library/Android/sdk"
  else
    ANDROID_HOME="$HOME/Android/Sdk"
  fi
fi
export ANDROID_HOME
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/$ANDROID_NDK_VERSION}"

# Gradle and the Android plugin run on Java 21. A newer default Java is not used,
# because the plugin supports new Java versions only some time after their release.
if [ "$(uname)" = Darwin ] && [ -d /opt/homebrew/opt/openjdk@21 ]; then
  export JAVA_HOME=/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home
fi

# A build server cleans everything git does not track except target/, so the
# downloaded libraries must live there to survive until the next build.
if [ "$(uname)" = Linux ]; then
  export GRADLE_USER_HOME="${GRADLE_USER_HOME:-$PWD/target/gradle-home}"
fi

export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"
