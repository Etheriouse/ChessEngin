# AyaEngin — Downloads & platform support

[← Back to README](README.md) · [GitHub Releases](https://github.com/Etheriouse/AyaEngin/releases)

Choose a binary matching **both the operating system and the CPU architecture of your application process**, not just the hardware. Android and Linux `.so` files are not interchangeable. iOS device and simulator libraries are also distinct.

## Where to download

- **[GitHub Releases](https://github.com/Etheriouse/AyaEngin/releases):** precompiled binaries or SDK archives, when attached to a published release.
- **Repository files:** the tables below link to the expected binary paths in `dist/`. The Download links request raw files on GitHub if those files are committed to the current branch.
- **Local builds:** if the binaries are not published or committed, run the corresponding Makefile from the repository root to generate them.

The paths below are the distribution layout defined by the Makefiles. This page is not a guarantee that every listed binary has already been compiled, tested or uploaded. For Kotlin integration, also obtain matching generated bindings and C headers where required.

## Windows

[Browse `dist/windows/`](dist/windows/)

| Architecture | Rust target / directory | Binary |
| :--- | :--- | :--- |
| x86_64 (64-bit) | `x86_64-pc-windows-msvc` | [Download DLL](dist/windows/x86_64-pc-windows-msvc/aya_engine.dll?raw=true) |
| ARM64 | `aarch64-pc-windows-msvc` | [Download DLL](dist/windows/aarch64-pc-windows-msvc/aya_engine.dll?raw=true) |
| x86 (32-bit) | `i686-pc-windows-msvc` | [Download DLL](dist/windows/i686-pc-windows-msvc/aya_engine.dll?raw=true) |

```powershell
make -f Makefile.windows
# Or build just one architecture:
make -f Makefile.windows x86_64-pc-windows-msvc
```

Use the DLL matching the architecture of the application or JVM. For example, an x64 JVM running under emulation on Windows ARM64 requires the x64 DLL.

## Linux

[Browse `dist/linux/`](dist/linux/)

These targets use GNU/Linux (glibc), not musl.

| Architecture | Rust target / directory | Binary |
| :--- | :--- | :--- |
| x86_64 | `x86_64-unknown-linux-gnu` | [Download SO](dist/linux/x86_64-unknown-linux-gnu/libaya_engine.so?raw=true) |
| ARM64 | `aarch64-unknown-linux-gnu` | [Download SO](dist/linux/aarch64-unknown-linux-gnu/libaya_engine.so?raw=true) |
| x86 | `i686-unknown-linux-gnu` | [Download SO](dist/linux/i686-unknown-linux-gnu/libaya_engine.so?raw=true) |
| ARMv7 (hard-float) | `armv7-unknown-linux-gnueabihf` | [Download SO](dist/linux/armv7-unknown-linux-gnueabihf/libaya_engine.so?raw=true) |
| RISC-V 64 | `riscv64gc-unknown-linux-gnu` | [Download SO](dist/linux/riscv64gc-unknown-linux-gnu/libaya_engine.so?raw=true) |
| PowerPC 64 LE | `powerpc64le-unknown-linux-gnu` | [Download SO](dist/linux/powerpc64le-unknown-linux-gnu/libaya_engine.so?raw=true) |
| IBM Z (s390x) | `s390x-unknown-linux-gnu` | [Download SO](dist/linux/s390x-unknown-linux-gnu/libaya_engine.so?raw=true) |

```sh
make -f Makefile.linux
# x86_64 and ARM64 only:
make -f Makefile.linux common
# Or one target:
make -f Makefile.linux aarch64-unknown-linux-gnu
```

Compatibility with older Linux distributions depends on the glibc version used at build time.

## Android

[Browse `dist/android/`](dist/android/)

| Android ABI / directory | Rust target | Binary |
| :--- | :--- | :--- |
| `arm64-v8a` | `aarch64-linux-android` | [Download SO](dist/android/arm64-v8a/libaya_engine.so?raw=true) |
| `armeabi-v7a` | `armv7-linux-androideabi` | [Download SO](dist/android/armeabi-v7a/libaya_engine.so?raw=true) |
| `x86_64` | `x86_64-linux-android` | [Download SO](dist/android/x86_64/libaya_engine.so?raw=true) |
| `x86` | `i686-linux-android` | [Download SO](dist/android/x86/libaya_engine.so?raw=true) |

```sh
make -f Makefile.android
# ARM64 only:
make -f Makefile.android arm64-v8a
# Choose ABIs and Android API level:
make -f Makefile.android ABIS="arm64-v8a x86_64" API=24
```

The Makefile defaults to Android API 24 (Android 7.0). Choose an API level compatible with the application's minimum SDK. Copy the ABI directories into the appropriate Android `jniLibs` source directory. Use an up-to-date NDK and verify 16 KB page-size compatibility before publishing.

## macOS

[Browse `dist/macos/`](dist/macos/)

| Architecture | Target / directory | Binary |
| :--- | :--- | :--- |
| Apple Silicon | `aarch64-apple-darwin` | [Download DYLIB](dist/macos/aarch64-apple-darwin/libaya_engine.dylib?raw=true) |
| Intel | `x86_64-apple-darwin` | [Download DYLIB](dist/macos/x86_64-apple-darwin/libaya_engine.dylib?raw=true) |
| Universal (Intel + Apple Silicon) | `universal` | [Download DYLIB](dist/macos/universal/libaya_engine.dylib?raw=true) |

```sh
make -f Makefile.apple macos
# Apple Silicon only:
make -f Makefile.apple aarch64-apple-darwin
```

The universal library combines both macOS architectures with `lipo`.

## iOS / iPadOS

[Browse `dist/ios/`](dist/ios/)

| Environment | Target / directory | Binary |
| :--- | :--- | :--- |
| Physical iPhone / iPad (ARM64) | `aarch64-apple-ios` | [Download static library](dist/ios/aarch64-apple-ios/libaya_engine.a?raw=true) |
| Simulator (Apple Silicon) | `aarch64-apple-ios-sim` | [Download static library](dist/ios/aarch64-apple-ios-sim/libaya_engine.a?raw=true) |
| Simulator (Intel) | `x86_64-apple-ios` | [Download static library](dist/ios/x86_64-apple-ios/libaya_engine.a?raw=true) |
| Universal simulator | `simulator-universal` | [Download static library](dist/ios/simulator-universal/libaya_engine.a?raw=true) |

```sh
make -f Makefile.apple ios
# Physical devices only:
make -f Makefile.apple aarch64-apple-ios
# macOS and iOS together:
make -f Makefile.apple
```

The universal simulator archive contains both simulator architectures, not the physical-device library. Use the correct archive for each Kotlin/Native target. The Makefile does not generate an XCFramework; this can be packaged separately with the generated headers if needed.

## Build prerequisites

All builds require Rust (edition 2024), Cargo, Rustup and GNU Make. The Makefiles install the corresponding Rust targets, but not every native SDK or linker.

| Platform | Additional tools |
| :--- | :--- |
| Windows | Visual Studio C++ Build Tools, MSVC x64/x86 and ARM64 components, Windows SDK with matching architecture libraries. |
| Linux | GCC and the appropriate GNU cross-compilers and target development libraries. Linux x86_64 or WSL2 is a convenient host. |
| Android | Android SDK/NDK (r28 or newer recommended) and `cargo-ndk`. |
| macOS / iOS | macOS, Xcode and the relevant Apple SDKs. |

For Android, install `cargo-ndk` using `make -f Makefile.android install-ndk-tool` or `cargo install cargo-ndk --locked`. For cargo-ndk 4.x, the Android Makefile must pass the API level using `--platform $(API)` (or `-P $(API)`), not `-p $(API)`.

## Distribution layout

```text
AyaEngin/
├── README.md
├── DOWNLOADS.md
├── Cargo.toml
├── Makefile.windows
├── Makefile.linux
├── Makefile.android
├── Makefile.apple
└── dist/
    ├── windows/<rust-target>/aya_engine.dll
    ├── linux/<rust-target>/libaya_engine.so
    ├── android/<abi>/libaya_engine.so
    ├── macos/<rust-target>/libaya_engine.dylib
    ├── macos/universal/libaya_engine.dylib
    ├── ios/<rust-target>/libaya_engine.a
    └── ios/simulator-universal/libaya_engine.a
```

When distributing a release, include the appropriate native binaries, version-matched Kotlin bindings and C headers (where needed), and the instructions for linking/loading them. The 19 target builds and two universal outputs are separate native files, not a single cross-platform binary.
