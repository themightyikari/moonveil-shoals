<p align="center"><a href="https://github.com/themightyikari/moonveil">Desktop aquarium ↗</a>　 ·　 <a href="https://github.com/themightyikari/moonveil-cove">3D wallpaper ↗</a>　 ·　 <strong>Exploration game</strong></p>

<h1 align="center">Moonveil Shoals</h1>
<p align="center">An underwater exploration game for Windows, in development by <a href="https://github.com/themightyikari">themightyikari</a>.</p>

<p align="center"><a href="https://themightyikari.github.io/moonveil-shoals/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/film/cover.jpg"><img alt="Swimming beneath violet shelves, through a shallow channel and past the submerged courtyard" width="100%" src="docs/film/shoals.webp"></picture></a></p>
<p align="center"><strong><a href="https://github.com/themightyikari/moonveil-shoals/releases/download/v0.17.0-preview/Moonveil-Shoals-17-Windows-x64.zip">↓ Download the Windows x64 preview</a>　 ·　 <a href="https://themightyikari.github.io/moonveil-shoals/#atlas">Explore the seed gallery</a>　 ·　 <a href="https://themightyikari.github.io/moonveil-shoals/#film">Watch the swim</a></strong></p>

## Your first dive

Start in a pearl garden on seed **693417**. Follow the seafloor until the colors change, surface beside a palm-covered island, or follow a hunting dolphin out beyond the reef. Save the world to return to your last view. Animals remember recent encounters and familiar neighbors.

1. Download [Shoals 17](https://github.com/themightyikari/moonveil-shoals/releases/tag/v0.17.0-preview) and extract the whole ZIP. Keep the **compiler** folder beside **Moonveil Shoals 17.exe**. The preview is unsigned. Windows may show an unknown publisher warning.
2. Run **Moonveil Shoals 17.exe**. Swim with **WASD**, drag to look, hold **Space** to rise or **C** to dive. Xbox controllers work too.
3. Press **F12 → Habitats** to choose a dive. Press **Page Down** for another habitat or select the same one again to look for a different site.
4. **N** creates a world, **F5** saves, and **O** opens the library. Try seeds **405** and **2036**. [Controls and field notes](EXPLORE.md)

[![Surface swim past the island followed by a dive through the waterline](docs/film/shore.webp)](https://themightyikari.github.io/moonveil-shoals/#surface)

*The island on seed 693417. [Play the full waterline crossing](https://themightyikari.github.io/moonveil-shoals/#surface).*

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

The game uses a custom Rust and wgpu renderer. Terrain streams around the player in a roughly two-kilometre world. Performance depends on the scene and your hardware. There can still be clipping, abrupt changes in lighting and uneven frame times. NVIDIA runtime files are excluded from the download. **U** opens water settings, **Y** opens graphics settings.

To report a view, use **Backspace** and attach the PNG from **Pictures / Moonveil** to a [GitHub issue](https://github.com/themightyikari/moonveil-shoals/issues). The PNG contains the seed, camera and graphics settings. Nothing is uploaded automatically.

[Build from source](game/README.md) · [Terrain and simulation](game/src/island/) · [Artwork and licenses](CREDITS.md) · [Project history](PROJECTS.md)

Shoals grew out of [Moonveil Cove](https://github.com/themightyikari/moonveil-cove), the hand-built 3D successor to the [Moonveil aquarium](https://github.com/themightyikari/moonveil). **Ahmet Şahin** created [PC Aquarium](https://github.com/ahmtsahin/pc-aquarium), the original project that made these experiments possible.
