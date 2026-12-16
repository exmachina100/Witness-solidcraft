# SolidCraft app icon

The SolidCraft app icon: its sources (`shared/source`, `macos/source`) and the platform exports
built from them (`linux`, `macos/exports`, `windows`).

## In this fork

The icon of this build is the Witness W: `crates/viewport/src/app_icon.rs` draws it, and the `linux`
and `windows` exports and `macos/exports/icon.icns` hold the same drawing. Not changed yet:
`macos/source` and `macos/exports/Assets.car` are still SolidCraft's icon, because only Apple's
`actool` can build them. Replace them before a macOS build is given to anyone.

## Licence

The app icon is part of SolidCraft's branding, under the SolidCraft Brand Licence
([LICENSE-BRAND](../../../LICENSE-BRAND)), not MIT OR Apache-2.0. Use it as part of SolidCraft;
using it for anything else, including a fork published under another name, needs the maintainers'
written permission first. ATTRIBUTION.md lists every file with its licence.
