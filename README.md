# Lights

For [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust). A glowing item you hold glows around you, and your friend's torch glows around them on your screen too. A glowing item lying on the ground or set in an item frame glows where it is.

The glow is only a picture: it never places a block and never changes the game's light level. A spot that is dark enough for monsters stays dark under a glow, and [Map](https://github.com/ameliiom/map)'s marks still show it. Placing a real torch with a right-click is [Hands](https://github.com/ameliiom/hands)' **Torch Hand**.

A fork of [Aurora Lights](https://github.com/NetFeez/aura-lights-mod) 0.1.5 by NetFeez (Apache-2.0); see [NOTICE](NOTICE) for what changed.

## Settings (Options > Mods > Lights)

| Setting | Default | What it does |
|---|---|---|
| Friends' glow | On | A glowing item in a friend's hand glows around them. |
| Glow of dropped items | On | A glowing item lying on the ground glows where it is. |
| Glow of framed items | On | A glowing item in an item frame glows where it is. |
| Coloured glow | Off | Colours the glow by its source (warm torch, blue soul fire). Not Minecraft's own look. |
| Enchanted glow | Off | A faint glow around enchanted gear. Not Minecraft's own look. |

Your own hand always glows. English and Arabic.

## Measured (owner's PC, integrated AMD GPU, Horizon f037744, two players, 2026-11-29)

| Case | Result |
|---|---|
| Your friend holds a torch in a dark stone room | the floor and walls around them glow on your screen; without Lights the room stays dark around them |
| Frames per second, frame cap lifted, with Lights | 66 standing or walking with a torch, 135 empty-handed |
| The same without Lights (an earlier run, the game's own dynamic lights off then) | 100 standing and 161 walking with a torch, 185 empty-handed |

The two runs differ in more than Lights, so the cost of Lights alone is not pinned down yet.

## Install

1. Copy `lights.hmod` into `%APPDATA%\horizon\horizon-native-mods\`.
2. Add the line `mod.lights:true` to `%APPDATA%\horizon\horizon-mods.txt`.
3. Build: the launcher's Mods page **Build**, or `horizon-launcher native-build --instance horizon --trust-native-code`. A native mod runs with your rights: install it only from a source you trust.

Client only. Built for Horizon Nightly `f037744` (2026-11-21).

## Licence

Apache-2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE). Not affiliated with the Horizon project.
