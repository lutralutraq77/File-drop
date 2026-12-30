#!/usr/bin/env bash
# Builds the Rust programs for phones, the test app, and the app with the made-up screens.
# Needs: ANDROID_HOME with an NDK, Gradle 8.13 or newer, Java 21, and once:
#   rustup target add aarch64-linux-android x86_64-linux-android
set -euo pipefail
cd "$(dirname "$0")"
: "${ANDROID_HOME:?set it to the folder of the Android SDK}"
NDK="$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)/toolchains/llvm/prebuilt/linux-x86_64/bin"
build() { # build <Rust's name> <Android's name>
  local linker
  linker="CARGO_TARGET_$(echo "$1" | tr 'a-z-' 'A-Z_')_LINKER"
  env "$linker=$NDK/$1"29-clang cargo build --release --manifest-path ../Cargo.toml --target "$1" -p file-drop -p screens
  mkdir -p "app/src/main/jniLibs/$2"
  cp "../target/$1/release/file-drop" "app/src/main/jniLibs/$2/libfile_drop.so"
  mkdir -p "screens/src/main/jniLibs/$2"
  cp "../target/$1/release/screens" "screens/src/main/jniLibs/$2/libscreens.so"
}
build aarch64-linux-android arm64-v8a
build x86_64-linux-android x86_64
gradle --console=plain -q --max-workers=1 assembleDebug
echo "Made $PWD/app/build/outputs/apk/debug/app-debug.apk"
echo "Made $PWD/screens/build/outputs/apk/debug/screens-debug.apk"
