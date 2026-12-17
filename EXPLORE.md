# Moonveil Shoals 32

## Your first night on shore

Open Moonveil Shoals in the Start menu or use the optional desktop shortcut. Your first world starts on seed 693417. Your next launch loads your last saved world. Shoals 32 stores its saves separately from earlier builds.

**Xbox**  Press Y for inventory, B for building plans (A on Classic) and Menu for pause. Switch tabs with LB or RB. Select with A and back out with B. X interacts. Use View + X to put tools away or equip them again. In build mode on land, D-pad down also puts them away.

**Keyboard**  I opens inventory. Tab opens plans. P pauses. Use the arrow keys and Enter, or click an entry. Right-drag to aim. Left click or Enter uses the equipped item. E or X interacts. Scroll or press R to rotate. Q changes the snap point. Middle click removes a piece. B equips or stows tools. F5 saves.

| Slot | Item | What to try |
| --- | --- | --- |
| 1 | Wood axe | Hit a trunk repeatedly, then collect more logs. You get a tree seed from the first felling and occasionally thereafter. You can also cut grass. |
| 2 | Shovel | Cut into a low bank. Digging clears plants. A sandy margin appears close to sea level. |
| 3 | Pickaxe | Chip harder ground after the shovel stops. Fresh cuts yield stone. |
| 4 | Hoe | Clear vegetation for a garden. Slots 6 and 7 are planting modes. |
| 5 | Machete | Cut grass to find occasional grass seeds, or use it in a boar encounter. |
| 6 | Sow grass | Spend a grass seed on bare, suitable soil. Growth takes about 15 seconds of play. |
| 7 | Plant tree | Leave room for roots. A tree seed grows into a sapling and reaches maturity in about 90 seconds of play. |
| 8 | Campfire | Spend 3 logs and 6 stone on a level patch above the tide. |
| 9 | Torch | Carry a light. Choose the forge under Plans, then Camp. |
| 0 | Remove | Recover materials from the targeted station or building piece. |

Walk a little uphill from the waterline and look down for loose stones. Gather them with X on the controller or E on the keyboard. Start with 8 logs. Select Campfire, stand about two metres back and aim at the ground. Use RB on Console 1 to place it. Face the flames and interact to sit and save. Sitting heals you. Move or interact again to stand. The default cycle takes 20 minutes per day. Pause stops growth and time.

## Movement and camp life

Press D-pad up or F1 for first or third person. At the surface, tap Jump to breach, then let go before jumping again. Hold it while swimming up to a low landing to climb out. The shoulder camera moves closer when there is an obstacle behind you.

In Plans you can walk and aim with both sticks. Press LB or RB to change categories, use the D-pad to browse pieces and turn the preview with LT or RT. Press A to equip, then use Place. On keyboard, use WASD, right-drag, R, the arrow keys and Enter. Red means you need a different spot or more materials. Green means the piece is ready. Inventory and Pause stop the clock. Plans stays live.

Use Find tree in the Field guide to practice. Watch the cut open and the tree lean as it takes damage. Nearby trees can take a hit from a falling trunk. Clearing grass supplies fiber and felling trees supplies resin. Use them for the shelters and lamps in Plans.

Face a shore boar with your hands free or a hand tool equipped. Press RS or L for target lock. Press it again to release. Target lock selects the machete. Roll in the direction of the left stick with B (A on Classic), or use Left Alt on a keyboard. A roll uses 28 stamina. With the machete equipped, hold View and press the Plans button to build. Use X or E at a dropped parcel.

Place a fire on dry ground. Select Split-log spit in Cooking and aim at the fire ring to fit it. Interact with the spit to hang meat and return after 16 seconds of heat. A smoking basket takes 40 seconds near the flames. Heavy rain interrupts cooking unless the fire has shelter. A rain hood fits over the same fire as the spit. Collect a finished meal and use Crafting in Inventory to eat. A hide mantle at a workbench reduces incoming damage.

Interact with a chest to move items into storage or retrieve them. Empty it before removal. Put a cot or mat under a roof or near a shelter and interact after 17:00 or before 06:00 to recover and save at dawn. Sitting by the fire still saves immediately. If your health reaches zero, you keep your pack.

## Crafting

Choose Crafting in Inventory. The menu shows which stations are close enough. At the fire turn a log into 2 charcoal or cook meat to restore health. At the forge, spend 3 stone and 1 charcoal per iron. Two iron and a log improve the pick. Fit a workbench on a floor from the Camp tab for 4 logs. There you can improve the axe, multiply a grass seed or use hide for a dressing. The first combat encounter is a shore boar. Give it room if it paws the ground. Interact with a dropped parcel to take meat and hide.

## Building a landing

Open Plans and select Decks, then Floor. Place it on a clear bank for 3 logs. Aim past its water-facing edge and place a Pier. For a shelter, attach a doorway and walls by aiming at the edges of a floor, then aim at the floor for a roof. Select Level again to sample a different elevation. Use the Field guide under Pause to jump to a tree, a shore or your latest landing.

Dig a shallow channel back from the shore for a moat. At sea level the water surface covers the lowered terrain, including isolated pits. Water has a visual wash at the cut. There is no simulated current or finite volume. The cutting limit is 8 metres below the original bank. Leave room to jump out or raise a slope back to the surface. Trees, floors and fire rings protect their immediate footprint.

## Exploring the new sites

Use the map at the upper right. Shift + M cycles between an 82 m local view, a 246 m overview and a hidden map. North stays at the top. The white pointer shows your heading and small dots mark recent positions. Press H to bring the controls back if hidden.

Select Beach under the map to land at the water’s edge. Press it again to visit the other shore habitats in this world. The labels under the map identify Shell shallows, High tide line, Grass dunes and Shingle cove. Walk up from the water and look for the line of washed kelp and driftwood. Taller grass and bushes grow farther back, where the waves reach less often. A rocky headland can interrupt a beach.

Select Temple under the map. Cross the water, then look for openings on either side of the first altar. Take the stairs up to the high gallery or down to the tidal crypt. Both wings reconnect in the round hall. From there, climb to the last shrine. The layout and the side with the high gallery vary by temple. On the local map, amber shows high passages, pale stone shows the main floor and turquoise shows low passages.

Grass height and color change as you cross the hills. Look for flowers on gentler slopes with soil, especially below the highest ridges. Use M to open Places, pick a numbered island and try the Open plain, Alpine meadow or Fern gully.

Select Trench to visit a deep passage. Swim along the turquoise line on the map. Look for light through openings in the roof. Press the same button again to move to another entrance.

New geography appears on current generation worlds. Try 693417 for three islands and all three temple designs. Use N to create a fresh world, O to open your library and F5 to save.

## Checking the shoreline

Use `--island-review --seed 693417 --strand-study` for a visual review. It records a short walk from each available beach landing in `beaches.csv` and saves pictures looking along the beach in both directions. The visibility study also records submitted water and horizon triangles with the new checks off and on. This comparison measures geometry and pixels. It does not measure frame times.

## Recording frame times

Run `"Moonveil Shoals.exe" --island-review --seed 693417 --lod-benchmark --frames 3000` in a fresh writable output directory, using the full path to the executable. Keep the compiler folder beside the executable. Use MOONVEIL_WORLD_DIR to isolate review saves. There is no need to disable LOD. This writes summary.csv, a screenshot and the per-frame timings for each location. Subsequent runs in that directory overwrite them.

The review renderer uses a 1280 × 720 native render target, map and HUD, an animated camera at a fixed simulation step and a GPU completion fence on each frame. It excludes world generation, arrival, 120 warmup frames, monitor presentation, upscaling and generated frames. The low rates are 1000 divided by the mean milliseconds of the slowest 1% and 0.1% of frames. The tier columns count instrumented geometry submissions. They do not include every shader, horizon or post-process pass.

For a visibility check, use the same command with `--visibility-study` in place of `--lod-benchmark --frames 3000`. The program renders identical poses with the rock visibility check off and on. Compare the selected triangle counts and changed pixels in `visibility.csv`. For a navigation check, use `--temple-walk` to walk each circuit in both directions and write `circuits.csv`. Use `--expedition-study` to include vegetation and animal obstacles in the walks and to record the views.

## Checking visual detail

Start in seed **405** and press **M**. The first island has a cloud forest, a pine ridge and a fern gully. Try looking back down the trail as you walk, then zoom in on a tree. Use **Caves** on that island for a dry limestone hall and a submerged garden. Seed **2036** has a longer chain of islands.

Projected size at the internal rendering resolution determines the mesh detail. A tall tree viewed down a slope can retain more detail than a tree the same distance away viewed across a valley. Zoom affects this choice. The visual meshes do not replace collision, paths or animal memory. For an A/B test use `--full-geometry` on the command line. This forces the new mesh selectors to the highest tier. Tile streaming, visibility checks and the distant horizon still apply.

## Land wildlife

The local shortcut starts you on the meadow trail in seed **693417**. Your next session resumes the last saved world. On foot, the lower left of the screen shows your surroundings. Look at a nearby animal to see what it's doing.

Press **M**, select a numbered island pin and choose **Land wildlife**. Choose an animal to move to an open sightline near a living individual. Walk to widen the view again, or adjust the zoom with the mouse wheel. Select the same species again to try a different individual. The animals continue moving on their own. Stay back to watch them and try approaching to see how they react. Press **H** to hide the dock.

- Watch the doe and fawn. The younger deer follows a doe, who can pause if they get separated. Stags watch for danger.
- Follow a fox from a distance. It can stalk hares and pheasants, sprint after them and break off the chase. Other prey can react to a neighbor bolting. Chases do not kill or remove residents.
- On the ridges, watch ibex travel in groups. Near the low plants, look for tortoises that stop when you get close.

Each wildlife visit identifies an animal by island, type and number. Try watching a hare quietly, then approaching it quickly. Foxes can revisit hunting spots, and herd members recognize companions. Familiarity and caution change as you spend time nearby. Save with **F5** and reopen the same world with **O**. The game keeps the residents, positions, current activities and memories. Memories fade while you are near that island. Another world created from the same seed has its own history.

## Caves

In a current world, press **M**, choose an island and click **Caves**. Use **Next island** to look for different stands of plants and openings. The entrances are part of the terrain. You can leave a tour stop on foot or swim back toward daylight. Backspace saves a screenshot.

| Biome | Places | What to look for |
| --- | --- | --- |
| Root caverns | Fern stair, Moth roost, Hanging springs | Walk the western fault. Ferns spread from moist rubble. Lantern moths flutter near the floor. Root curtains hang from the ceiling. |
| Limestone halls | Moss gate, Amber court, Candle vault | Watch for bats above the stone pillars. Look for fluted pillars, pleated mushrooms and patches of moss between the ruins. |
| Pearl reef caves | Pearl fringe, Bell gardens, Glass nursery | Dive to the eastern gallery and follow the pale fans into the blue bell colonies. The small silver fish turn together. |
| Blackwater caves | Feather channel, Sponge hollow, Ray shelter | Enter from the west at depth. Watch the rays moving between copper fans and tubular sponges. |

### Side passages

Explore the bend between the pillars and the gate in the limestone halls. The lateral passage opens into a different formation on each island. On seed **2036** the numbered islands show Pillar arcade, Twin chambers, River loop, Bell chamber and Braided galleries in that order. Another seed can repeat or omit a layout. The two submerged tunnels also change their side bays and approach widths independently.

### Cave wildlife

Keep the display visible and centre a lantern moth at Moth roost. Its number, current activity and response appear on the screen. Keep a distance of three or four metres and wait for a moth to become familiar with you. Move to within a metre and it can become wary. Watch the other moths take alarm or evade a bat. At Bell gardens look for minnows darting in to forage when a ray disturbs the bed.

Press **F5** to save, then **O** to reopen the same world. The save records individual caution, feeding locations, activity and relationships. Simulation runs near the player and resumes when you return. Starting another world with the same seed keeps separate memories. Pursuits never remove residents.

## Geography

Every seed draws from one to five inhabited islands around the original bay. Smaller rocks, cays and offshore banks are unnumbered. The pins in **M** lead to the islands with trails, wildlife and caves. Each pin opens 22 destinations. The amber dot shows your position within the chart.

- **693417** starts on a high mesa. Visit **Alpine meadow** on pin 1 and follow the ridge downhill. The forested lagoon on pin 3 has a different shoreline.
- **405** has a single inhabited island cut by tidal narrows. Compare the sea cliffs and climb from **High pass** to **Summit**.
- **2036** has five inhabited islands. Compare the broken cape on pin 1 with the open sound on pin 5. **Next island** steps through the wildlife lists.

Large islands can grow longer headlands. On smaller islands the ridges can retract and sink closer to sea level. The main cave crossings and the trail junctions share a layout so you can recognize a route after changing seeds.

In the sea, visit **L** for Landmarks. Swim around a wreck to see how the banks frame the approach. The same plant groups can form on a suitable slope out in the open reef. The seed controls a group's shape, scale, colours and orientation. Local relief, buildings and fish routes can prevent individual plants or an entire group from growing.

[Landscape references](LANDSCAPES.md) show the visual direction for the terrestrial habitats.

## Land biomes

| Region | Local habitats |
| --- | --- |
| Forest | Cloud forest, fern gullies, orchid woods |
| Plains | Tall grass, wildflower fields, savanna |
| Mountains | Summit crags, alpine meadows, pine ridges |
| Coast | Dunes, palm bays, salt scrub |
| Limestone | Cliff gardens, sinkholes, limestone outcrops |

The amount and placement of each habitat depend on the seed. **M** opens Places. **Summit**, **High pass** and **Alpine meadow** are connected by mountain trails. Compare the view toward the channel from **Summit** on different islands. Try other worlds through **N**. Use **Open plain** and **Old growth** to see the difference in tree cover.


## Exploring the islands

The eastern and western islands each have 22 destinations. Press **Enter** to cycle through them. **Home** returns to the saved home view and **1–8** still take you to the ocean views.

- **Meadow trail** leads uphill between wildflowers. Take the inland fork for the ruins. One island has a round stone gate and the other has two carved guardians.
- **Rainforest** starts in the shade of the trees. Walk downhill to find a loop among the ferns. The label at the lower left changes as you cross into a different plant community.
- **Spring steps** and **Root grotto** lead into opposite sides of a new crossing. Follow the sloping rock to the water and swim to the far ramp. At the junction, turn into the long passage toward the old tide hall. Look for hanging roots where light enters from above.
- **Forest cave** faces the entrance to **Tide hall**. Walk through the carved gateway to a tidal pool. Swim straight across and climb the opposite bank to reach **Sun shrine**. Keep going to come out on the other side of the island.
- **Return gallery** is a side passage with mineral beds, roots and shelf fungi. Follow the crystals down to the pool. The side passage branches off a different bank on each island.
- **Drowned arch** starts underwater. Follow the piers toward the light. The flooded channels connect the central waterway to the open ocean.
- **Diving quay** is the original stone platform. Run forward and jump, then dive into the channel. To walk ashore again, swim toward sand and keep moving as the water gets shallow.

Drag to look. Use **WASD** to walk or swim. Hold **Shift** to run. Press **Space** to jump, hold it underwater to rise, or hold **C** to dive. On an Xbox controller, move with the left stick and look with the right. Press the right trigger to jump or rise, the left trigger to dive, and click the left stick to run on the console layouts.

Press **O** for your library and **F5** to save. Shoals 32 uses its own save folder. Choose a Shoals 23 world to explore a copy with the new cave layout. The original remains in the earlier folder. Choose **Preview upgrade** on an older world to explore a copy with the new islands, or press **N** for a new seed. Shoals 32 writes to `%LOCALAPPDATA%\Moonveil Island\Worlds\Shoals 32`. **Backspace** saves a picture and camera details under Pictures / Moonveil.

## Find a habitat

Press **F12** and click **Habitats**. Selecting the same kind of habitat near its entrance looks for another example. **Page Down** and **Page Up** cycle through the habitats. Try **G** to stop drift and watch an area for a minute. Wildlife varies over time.

| Reef | Habitat | What to look for |
| --- | --- | --- |
| Lagoon | Flood channels | Watch a shoal of juveniles move between the banks as the current carries leaves along the sand. |
| Pacific | Feeding fronts | Look along the translucent chains of salps. Baitfish gather along this seam in the water. A hunting pass can break their formation. |
| Kelp | Raft edges | Swim just below the floating fronds. Small fish tuck up under the canopy when a hunter approaches. Look for seals along the edge. |
| Ember | Cold margins | Trace the shell beds around the cooled chimneys. Scavengers work the edges, close to the active vents. |
| Moonveil | Twilight chambers | Pass between the violet shelves. Watch the fringe of lights respond to you and to animals swimming under the arch. |
| Ruins | Silted courtyards | Cross the broken colonnade and look through the arch. Small fish use the gaps in the half-buried masonry for cover. |
| Abyss | Whale falls | Follow the spine from tail to skull. Watch for scavengers moving between the broken ribs and the surrounding sediment. |

## Report a view

Press **Backspace** while swimming or paused. The clean PNG in **Pictures / Moonveil** includes the seed, camera and graphics settings. A JSON file beside it repeats those details. You can attach the original PNG to a GitHub issue. Check it before sharing. Include the JSON if you resized or re-saved the image. The game does not send files automatically.

For an effect that moves with the camera, press **V**, swim past it, then press **V** again to save a camera track. **Shift+B** replays the last track. The track records a route rather than a video of every animal and lighting change. Open **U** and try **Caustic light** on Natural, Soft and Off.

## How to watch a relationship develop


1. Press **Insert**, or open **F12** and click **Field notes**. The notes follow one nearby animal or seabed site and give you its bearing, distance and a short description of its activity. The five characters beside a name are a short tag derived from its persistent identifier. They help distinguish neighbors. The selection favors activity near the center of the view, and can include a subject on the other side of a rock.
2. At a garden, press **K** to find a crab or lobster. Give it some space for about 20 seconds, then move in close. Look for the change in its response. A large animal passing overhead can make it wary again.
3. Use **apostrophe** to watch residents of a coral head. Around larger fish, look for a small fish that breaks away, swims alongside and picks at its host. Some fish approach turtles and groupers, while others follow rays and otters into disturbed feeding grounds. A familiar partner gets preference when two animals are close enough to visit.
4. Use **9** or **0** to look for a shark or dolphin. Watch for an early split in a school that has encountered a hunter before. A predator can learn which way a particular fish tends to escape. A new sighting can take you away from the previous group.
5. Press **F5** and reopen the same world. Check the bottom of **F12** for the remembered population and encounter count. The count tracks the start of close encounters. It includes animals that have left the current view.

Only nearby animals learn during play. The game saves responses to people and danger, familiar companions, recent prey and productive feeding spots. The populations keep moving. A reopened world does not freeze an encounter at the instant of your save. Memories fade as simulation time passes. The game keeps up to 2,048 swimmer records and 768 seabed records per world and retires older entries. A fresh world with the same seed starts a separate history.

## Xbox controller

Connect an XInput controller and focus the game window. Press **Menu** for Game, Controller, Graphics and Field guide. Change tabs with the bumpers. Use the D-pad or left stick, **A** to select and **B** to go back. The three layouts apply to Shoals actions. The controller page also saves camera speed and vertical inversion.

| Action | Console 1 | Console 2 | Classic |
| --- | --- | --- | --- |
| Inventory | Y | Y | Y |
| Equip or stow | View + X | View + X | View + X |
| Open plans (hold View with machete) | B | B | A |
| Use shovel or chop | RB | RT or RB | RT |
| Place | RB | RB | RT |
| Remove while building | LB | LB | RB |
| Rotate a piece | LT / RT | LT / RT | Hold LT and move the right stick sideways |
| Previous or next snap | LS / RS | LS / RS | LS / RS |
| Roll with machete | B | B | A |
| Lock on with hands or hand tools | RS | RS | RS |
| Camera | D-pad up | D-pad up | D-pad up |
| Jump, board or rise | A | A | B |
| Sprint outside Build | Press LS | Press LS | Hold LB |
| Open or shut a gate | X | X | A with tools away, X in Build |

Hold the tool button to keep digging or chopping. Placement and removal require a fresh press. Aim at a gate within 4 m to use it. Y opens Inventory. In Build, D-pad left and right cycle the ten quick tools, up switches perspective and down stows on land or dives in water. View saves. Outside Build the triggers rise and dive, View toggles the dock and X opens dives when there is no gate in reach. D-pad left and right find sharks and dolphins. In the Field guide you can find a tree, a shore, your camp, landmarks, drift and weather. Custom names and typed seeds still need a keyboard.

## Building plans

The six tabs contain tools, decks, walls, roofs and frames, furniture and camp pieces. Choose a piece to return to the world. A green outline marks a valid placement. Red means the placement is blocked. Amber shows a piece selected for removal. Aim at an edge for a wall, or at the tile itself for a roof or furnishing. The snap setting starts on Auto for each selection. Cycle past the four fixed compass edges for independent floor and pier placement. Leave clear space beyond a ramp or steps.

Furniture follows your aim within the tile. You can put multiple pieces on a deck as long as they fit. The cot, sea chest and workbench are furnishings. They don't change your spawn point, store items or craft tools. Place a gate on an open edge, then interact with it. It saves open or closed. Camp looks for open footing when furniture occupies a tile. Use the Remove tool if you want to check which piece will be taken apart before reclaiming its timber.

## Display

The first launch requests a 1920 × 1080 window, reduced on smaller screens. Full screen follows the desktop. Ray tracing and DLSS start off. Frame generation uses the game's motion interpolation. During a camera cut, a pause or a loading transition it waits for consecutive views before blending again. Graphics switches and controller settings are saved separately from your world.

## Keyboard and mouse

Stow your tools first for travel shortcuts. In early worlds without building, the travel keys also work without Shift.

| Control | What it does |
| --- | --- |
| Backspace | Save the current game view in Pictures / Moonveil. |
| Page Down and Page Up | Visit the next or previous habitat. |
| End | Find a nearby school of baitfish. |
| Insert | Toggle live field notes. |
| F12 | Open dive sites and wildlife. |
| Minus and equals | Cycle through Moonveil views or visit another garden. |
| Backtick | Turn the Moonveil swim guide on or off. |
| Apostrophe | Find resident fish at a nearby coral head. |
| Comma and period | Cycle through the local Abyss dives or visit another basin. |
| / | Start or clear Abyss bearings. |
| Shift + 9 or 0 | Find a shark or a dolphin. |
| Semicolon | Look at the next nearby coral. |
| `[` | Cycle through the fissure, dormant field and chimneys. |
| `]` | Go to another volcanic field. |
| `\` | Toggle bearings through the nearest field. |
| F6 | Cycle through the courtyard, buried street and monument of the nearest district. |
| F7 | Visit the courtyard in the next district. |
| F8 | Find lanternfish. If there are none nearby, try a courtyard school. |
| F9 | Look for a whale or megalodon. This can take you to another part of the ocean. |
| F10 | Start or stop bearings through the nearest district. |
| Z | Find nearby Ember vents. |
| F2 | Cycle between the towers, aircraft graveyard and drop-off. If this bank lacks the requested feature, the game looks for another bank. |
| F3 | Travel to the next Mid-Pacific bank. |
| F4 | Turn on the local swim guide or clear it. |
| Q | Cycle between the sheltered beach, tidal channel and coral garden near a bay. |
| Shift + E | Visit the next generated bay. Q then takes you into the channel. |
| Shift + L | Open Landmarks and choose a view directly. |
| G | Switch drift on or off. Swimming also stops drift. |
| Drag with either mouse button | Look around. |
| W A S D, Shift | Walk or swim. Hold Shift to run or swim faster. |
| Space, C | Jump on land, rise or dive in the water. |
| H, F11 | Hide the controls or switch to full screen. |
| Home | Return to your home view. |
| K | Look at a nearby crab or lobster. Press again to visit another when there’s a clear view. |
| Shift + X | Look at a nearby colony. |
| Shift + I | Visit a regional site. |
| Shift + Tab | Open the Atlas. On the outer chart, select the pink arch markers for ruin districts, blue rings for towers or amber dots for graveyards. Space switches charts. |
| R, T | Change weather or light. |
| U, Y | Open water or graphics controls. |
| N, O, F5 | Create a world, open the world library or save. |
| J | Open saved views. |
| V, Shift+B | Start or end a swim recording, or replay the last swim. |
| P, Shift + F1 | Pause or show help. |
| F1, L, Left Alt | Toggle perspective, lock on or roll. |



## Shoals 17 survey archive

The release suite passed 383 tests and skipped 15. The separate habitat and fish surveys passed on seeds 693417, 405 and 2036. All 21 habitat visits had a clear starting position and about five metres of forward travel. The 21 screenshots contained the same metadata as their companion files. The 71-second swim has seven separate approaches with cuts between them. All 2,130 camera probes passed. These checks cover the sampled routes. They cannot rule out clipping or lighting issues elsewhere.


