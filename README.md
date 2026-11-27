# Lights

For [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust). A light you hold lights the world around you, and your friend's torch lights the cave for you too. A glowing item lying on the ground or set in an item frame lights its spot.

Lights only glows: it never places a block. Placing a torch with a right-click is [Hands](https://github.com/ameliiom/hands)' **Torch Hand**.

A fork of [Aurora Lights](https://github.com/NetFeez/aura-lights-mod) 0.1.5 by NetFeez (Apache-2.0); see [NOTICE](NOTICE) for what changed.

## Settings (Options > Mods > Lights)

| Setting | Default | What it does |
|---|---|---|
| Other players' lights | On | A light in another player's hand lights the world around them. |
| Dropped items | On | A glowing item lying on the ground lights its spot. |
| Item frames | On | A glowing item in an item frame lights its spot. |
| Tinted light | Off | Tints the light by its source (warm torch, blue soul fire). Not Minecraft's own look. |
| Enchanted halo | Off | A faint glow around enchanted gear. Not Minecraft's own look. |

English, Arabic and Spanish.

## Install

1. Copy `lights.hmod` into `%APPDATA%\horizon\horizon-native-mods\`.
2. Add the line `mod.lights:true` to `%APPDATA%\horizon\horizon-mods.txt`.
3. Build: the launcher's Mods page **Build**, or `horizon-launcher native-build --instance horizon --trust-native-code`. A native mod runs with your rights: install it only from a source you trust.

Client only. Built for Horizon Nightly `f037744` (2026-11-21).

## Licence

Apache-2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE). Not affiliated with the Horizon project.
