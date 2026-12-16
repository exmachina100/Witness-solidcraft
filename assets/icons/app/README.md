# App icon

The Witness W. `crates/viewport/src/app_icon.rs` draws it; the `linux`, `windows` and `macos`
exports hold the same drawing, and packaging copies them. `shared/source/windows_ico.rs` encodes the
icon inside the Windows program.

macOS gets the plain `icon.icns`. A layered icon for macOS 26 needs Apple's Icon Composer; add its
project and `Assets.car` here, and `CFBundleIconName` to `assets/platforms/macos/Info.plist.in`,
when there is one.

## Licence

Original Witness artwork, MIT OR Apache-2.0. SolidCraft's app icon is not in this fork.
