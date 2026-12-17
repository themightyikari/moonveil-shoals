# Credits and software notices

**[Ahmet Şahin](https://github.com/ahmtsahin)** created [PC Aquarium](https://github.com/ahmtsahin/pc-aquarium). Its Windows wallpaper integration, process sampling, procedural rendering and original process fish formed the foundation of this work. [themightyikari](https://github.com/themightyikari) developed the [Moonveil desktop fork](https://github.com/themightyikari/moonveil) from [d2e0908](https://github.com/ahmtsahin/pc-aquarium/commit/d2e0908). Thank you, Ahmet.

[Moonveil Cove 1.1.2](https://github.com/themightyikari/moonveil-cove/releases/tag/v1.1.2) supplied the hand-built 3D reefs, meshes, fish animation, shading, controller foundations and rendering tools. The [Shoals world code](game/src/island/) adds seeded world generation, weather, streaming terrain, saved worlds, wildlife and navigation.

## Game artwork and film

The [artwork inventory](ASSETS.md) and [original pack notices](ART-NOTICES.txt) document the artists, pack terms and in-game conversions. The Gullwatch film uses directed camera moves in the game on seed 693417. The new reef film follows a separate swim. Capture uses 1280 × 720 frames at 30 frames per second. Older habitat and camping studies remain on the site for comparison.

The [habitat gallery](https://themightyikari.github.io/moonveil-shoals/#atlas) uses in-game captures from seeds 693417, 405 and 2036. Each shows the first example selected by the habitat menu on that test run. The cameras in the 71-second swim are separate approaches on 693417. The waterline sequence was recorded with the public preview. The films were rendered at 30 frames per second in the native engine. The recording rate is independent of the live frame rate. Close wildlife studies use staged cameras. The project selector uses a capture from each named project.

The marble head is based on the [Statens Museum for Kunst scan of KAS2232](game/assets/SMK-David.md), a plaster cast after Michelangelo, released under CC0. [IP to Country Lite](game/assets/README.md) by DB-IP is distributed under CC BY 4.0.

## Distribution

The original work retains the authors’ [MIT notice](LICENSE). [Streamline bindings](game/src/streamline.rs) adapted from GTezA vodka-v055-mods larp-gpu carry GPL-3.0-or-later. The combined executable is distributed under [GPL-3.0-or-later](LICENSE-streamline.txt). Download the [matching source](https://github.com/themightyikari/moonveil-shoals/tree/v0.45.6) for Shoals 45.6, including the [build instructions](game/README.md). The standard installer contains no NVIDIA binaries. A separate installer includes the optional [Streamline 2.14.16 runtime](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) with its own terms. Both use the same Shoals executable.

The [third-party notices](THIRD-PARTY.md) cover open-source dependencies and the DirectX Shader Compiler. Each installer includes the compiler notices and the dependency license texts. No affiliation with the original author or hardware vendors is implied.

Doug supplied the setting and character history for The Awakening. The mending pier uses Kay Lousberg’s rope bundle A from [KayKit RPG Tools Bits 1.0](https://www.kaylousberg.com), supplied under [CC0](https://creativecommons.org/publicdomain/zero/1.0/). The game reads the bundled vertex and triangle data with its own cord material.
