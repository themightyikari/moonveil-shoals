<p align="center"><a href="https://github.com/themightyikari/moonveil">Moonveil Studio ↗</a>　 ·　 <a href="https://github.com/themightyikari/moonveil-cove">Moonveil Cove ↗</a>　 ·　 <strong>Moonveil Shoals</strong></p>

# Moonveil Shoals

<p align="center"><a href="https://themightyikari.github.io/moonveil-shoals/#camp"><img width="100%" src="docs/camp/spit.png" alt="The castaway roasting a meal beside the lagoon after dark. Shoals 32 on seed 2036."></a></p>

Explore an archipelago, find a dry stretch of shore and build a camp where you can return after a dive. Shoals runs on Windows in a custom Rust and wgpu engine. The world, trees you fell, channels you dig and contents of your chests persist between visits.

## Install Shoals 32 on Windows x64

Choose **one** installer. Both include the game and the DirectX Shader Compiler. No Rust installation or separate asset download is needed.

| Download | What’s inside |
| --- | --- |
| **[Windows Setup with optional DLSS](https://github.com/themightyikari/moonveil-shoals/releases/download/v0.32.0/Moonveil-Shoals-32-Setup-x64-with-DLSS.exe)** · 307 MiB | The game plus four local NVIDIA runtime files. For a compatible RTX GPU, read the terms in Setup and check the box to install DLSS Super Resolution. This option works offline. |
| **[Standard Windows Setup](https://github.com/themightyikari/moonveil-shoals/releases/download/v0.32.0/Moonveil-Shoals-32-Setup-x64.exe)** · 279 MiB | The same game without NVIDIA runtime files. Choose this if you don’t need DLSS. |

Run the downloaded EXE and open **Moonveil Shoals** from Start. Setup installs for the current Windows account. The installers are unsigned, so Windows may show an unknown publisher warning. Compare the file’s SHA-256 against the [published checksums](https://github.com/themightyikari/moonveil-shoals/releases/download/v0.32.0/SHA256SUMS.txt).

[Release notes and source](https://github.com/themightyikari/moonveil-shoals/releases/tag/v0.32.0) · [Interactive gallery](https://themightyikari.github.io/moonveil-shoals/) · [Keyboard and Xbox controls](EXPLORE.md) · [Build the installer](packaging/README.md)

## Your first camp

You arrive on seed **693417** with tools and eight logs. Look for six small stones along the upper beach. Press **X** on Xbox or **E** on the keyboard to pick them up. A campfire costs three logs and six stone. Aim at the fire and interact to sit and save.

<table><tr><td width="50%" valign="top"><a href="docs/camp/picker.png"><img width="100%" src="docs/camp/picker.png" alt="Controller plans showing the split-log spit above the fire"></a><br><b>Place a cooking spit</b><br>Open Plans with B or Tab. Choose Cooking, aim at your fire and turn the preview with the triggers. Green means it fits and you have the materials.</td><td width="50%" valign="top"><a href="docs/camp/hood.png"><img width="100%" src="docs/camp/hood.png" alt="A tiled rain hood over an open fire"></a><br><b>Cook through a shower</b><br>Roasting takes 16 seconds over a hot fire. A rain hood keeps the fire cooking. Store your food in a chest before heading inland.</td></tr>
<tr><td valign="top"><a href="docs/camp/fall.png"><img width="100%" src="docs/camp/fall.png" alt="A split palm tipping toward the sea"></a><br><b>Find a grove</b><br>Cut a trunk and watch which way it leans. A falling tree can knock another one down. Collect the wood and plant seeds where you want new trees.</td><td valign="top"><a href="docs/camp/hop.png"><img width="100%" src="docs/camp/hop.png" alt="The castaway swimming toward a sandy bank"></a><br><b>Return to shore</b><br>Tap Jump at the surface to rise above the waves. Switch between first and third person with D-pad up or F1. Carry a torch from slot 9 at night.</td></tr></table>

The 38 new plans cover outdoor kitchens, storage, shelters and lighting. Shore boars can drop meat and hide. Lock on with the right stick or **L** and roll with **B** while holding the machete or **Left Alt** on a keyboard. [See an encounter](docs/camp/lock.png).

**F5** saves the world and **O** opens your library. The game stores worlds under `%LOCALAPPDATA%\Moonveil Island\Worlds\Shoals 32`. Updating or uninstalling the game leaves them in place. Older versions keep separate folders.

## Explore the reefs

Press **F12 → Habitats** to choose a dive. Press **Page Down** for another habitat or select the same one again to look for another site. **N** creates a world. Try seeds **405** and **2036**. The films and dive gallery below are from the earlier exploration preview. The playable coastline and animal placement have changed since those recordings.

<p align="center"><a href="https://themightyikari.github.io/moonveil-shoals/#film"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/film/cover.jpg"><img width="100%" src="docs/film/shoals.webp" alt="Moonveil, Lagoon, Mid-Pacific and the underwater court on 693417"></picture></a></p>

[Play the waterline crossing](https://themightyikari.github.io/moonveil-shoals/#surface) · [Watch the habitat film](https://themightyikari.github.io/moonveil-shoals/#film)

## Where the twilight chambers form

In world 693417 the approach starts nearly 40 metres below the surface. On seed 2036, sunlight still reaches the floor. Pick a view to open the gallery at that dive.

<table><tr><td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/4"><img src="docs/atlas/site-693417-4.webp" alt="Twilight chambers in world 693417" width="100%"><br><b>Seed 693417 ↗</b></a><br>38.3 m deep</td><td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/405/4"><img src="docs/atlas/site-405-4.webp" alt="Twilight chambers in world 405" width="100%"><br><b>Seed 405 ↗</b></a><br>15.9 m deep</td><td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/2036/4"><img src="docs/atlas/site-2036-4.webp" alt="Twilight chambers in world 2036" width="100%"><br><b>Seed 2036 ↗</b></a><br>8.5 m deep</td></tr></table>

## Explore by habitat

The generator uses depth, terrain and local conditions to place habitat features. A seed determines the geography. What happens when you arrive depends on the animals in the area.

<table>
<tr><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/0"><img width="100%" src="docs/atlas/site-693417-0.webp" alt="Flood channels in Lagoon"></a><br><b>Lagoon · Flood channels</b><br>The current carries loose leaves between the grass banks. Wait just above the sand and watch the young fish leave cover to feed.</td><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/1"><img width="100%" src="docs/atlas/site-693417-1.webp" alt="Feeding fronts in Mid-Pacific"></a><br><b>Mid-Pacific · Feeding fronts</b><br>Look for translucent chains of salps against the blue. Sardines cross the current in waves. A dolphin approaching from the side can split the school.</td></tr>
<tr><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/2"><img width="100%" src="docs/atlas/site-693417-2.webp" alt="Raft edges in Kelp"></a><br><b>Kelp · Raft edges</b><br>Slide under the torn fronds at the surface. Small fish move between patches of shade while larger animals patrol the edges.</td><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/3"><img width="100%" src="docs/atlas/site-693417-3.webp" alt="Cold margins in Ember"></a><br><b>Ember · Cold margins</b><br>Look past the glowing vents. Cooler chimneys have pale shell beds around their feet. Scavengers work the slope between them.</td></tr>
<tr><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/4"><img width="100%" src="docs/atlas/site-693417-4.webp" alt="Twilight chambers in Moonveil"></a><br><b>Moonveil · Twilight chambers</b><br>Swim between the shelves and stop under the hanging lights. The glow follows small fish as they pass through the opening.</td><td width="50%" valign="top"><a href="https://themightyikari.github.io/moonveil-shoals/#site/693417/5"><img width="100%" src="docs/atlas/site-693417-5.webp" alt="Silted courtyards in Ruins"></a><br><b>Ruins · Silted courtyards</b><br>Follow the remains of a wall to the arch. The gaps between broken columns make good places to watch fish slip in and out of cover.</td></tr>
</table>

[![A whale fall on the deep sediment of the Abyss](docs/atlas/site-693417-6.webp)](https://themightyikari.github.io/moonveil-shoals/#site/693417/6)

**Abyss · Whale falls**　Follow the backbone toward the skull. Scavengers gather in the shelter of the ribs and pick through the sediment at their base. [Switch between three seeds](https://themightyikari.github.io/moonveil-shoals/#site/693417/6).

## Wildlife

<table><tr><td width="33%" valign="top"><img src="docs/atlas/animal3.webp" alt="Hawksbill in the game" width="100%"><br><strong>Hawksbill</strong><br>Follow the amber shell past a coral slope. Look for a small fish swimming alongside it.</td><td width="33%" valign="top"><img src="docs/atlas/animal6.webp" alt="Anglerfish in the game" width="100%"><br><strong>Anglerfish</strong><br>In the deeper water, look for the bobbing lure before the rest of the fish comes into view.</td><td width="33%" valign="top"><img src="docs/atlas/animal7.webp" alt="Seal in the game" width="100%"><br><strong>Seal</strong><br>Stay just below the canopy. Fish change direction as a seal closes in.</td></tr></table>

Press **Insert** for field notes on a nearby animal. Watch a school react to hunters with **End**, or visit crabs and lobsters with **K**. In an active world, a previous encounter can influence the next one. [Explore the wildlife code](game/src/island/shoal/)

## About this preview

The game uses a custom Rust and wgpu renderer. Terrain streams around the player in a roughly two-kilometre world. Performance depends on the scene and your hardware. There can still be clipping, abrupt changes in lighting and uneven frame times. The optional DLSS files use their own terms. **U** opens water settings, **Y** opens graphics settings.

To report a view, use **Backspace** and attach the PNG from **Pictures / Moonveil** to a [GitHub issue](https://github.com/themightyikari/moonveil-shoals/issues). The PNG contains the seed, camera and graphics settings. Nothing is uploaded automatically.

[Build from source](game/README.md) · [Terrain and simulation](game/src/island/) · [Artwork and licenses](CREDITS.md) · [Project history](PROJECTS.md)

Shoals grew out of [Moonveil Cove](https://github.com/themightyikari/moonveil-cove), the hand-built 3D successor to the [Moonveil aquarium](https://github.com/themightyikari/moonveil). **Ahmet Şahin** created [PC Aquarium](https://github.com/ahmtsahin/pc-aquarium), the original project that made these experiments possible.
