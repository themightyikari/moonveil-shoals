# The Awakening

The opening uses a separate world generation version. The beach shortcut still creates a standard world. Run the Windows game with `--awakening` to start on a new island, then use Worlds to return to that save. A fixed `--seed` is for temporary previews. Earlier builds cannot open the new scenario.

## Setting

Doug's player is an engineered descendant of the ancestral civilisation. The player wakes below a living shore where a net mender sees a familiar fork in the markings on their wrist. The mender speaks for the Followers. The player can ignore the invitation and use the workbench. Nothing here resolves how long the player slept, who opened the chamber or what exotic energy is.

Neri, the seal, the valve sequence and the current deep prism reward are local design choices. The prism is a normal inventory item. Keep any future exotic unlock separate from it and from craftable copies of the room.

## What to play

1. Release the latch with E or X. Rise in the middle of the tunnel for air. Dive under the last arch and head to the pier.
2. Speak twice with Neri to accept shelter. Claim the bed if desired. Check the seal beside the small shed door to add “Reed locker” to Plans.
3. Stand beside the opening and interact twice to fit a floor. Lift it from the adjoining tile. Check that your log count returns to its original value.
4. Collect driftwood and the coil of old netting behind the buildings. On the flat southern shore face west from the side nearest the public bench. Equip the hammer and select the locker in Plans. Rotate it, mark a site and deposit supplies. Save with F5. Return through Worlds and complete or cancel the project.
5. Return to the pier, drop through the uncovered square and try the two handles. The sound and bubbles change when a bearing seats. Revisit after saving to check the empty socket.

## How to extend it

- Keep the original lagoon and a permanent western exit. The north vault is a closed collision surface in the terrain mesh. Reserve space for the swimmer in the foliage pass as well as the physical cave.
- The house, bench, pier floor and locker use standard pieces. The example shed and the transferable design share one kit. The locker costs 14 logs and 8 fibre. Replacing one reed wall with a casement changes the bill to 16 logs and 5 fibre.
- The stocked pier panel is a real furnishing. Its presence is derived from the saved floor. The catch, conversation, supply bundles, bearings and reward flag are per-world data. The saved plan carries no loot or progression state.
- M23 provides the CC0 rope geometry. Use the adjacent credit in CREDITS.md. The resident is an existing short town character. The crab, pressure hardware, cloth, joint markings and pressure sounds are native work. The introductory resident and crab are scripted here. They do not yet participate in a village economy or wildlife memory.
- Keep the other cultures out of the starting cay until their different building and movement requirements can be tested in their own environments.

## Verification

Use a fresh temporary directory for `MOONVEIL_WORLD_DIR` for each native check. The review writes test saves and PNGs in the working directory and the chosen test world directory.

- `--island-smoke --awakening` runs the normal window startup out of sight and sends movement and interaction keys.
- `--island-review --workshop-check --borough-check --awakening --dawn-check --seed 405` exercises the pilot and workshop with the native renderer. Repeat with different seeds or leave off the seed for a fresh review.
- Run the Rust tests filtered by `awakening` to check the world flags, shelf, payment, piece rotations and one-time reward.

The review uses fixed observation points for the interaction checks. Its camera positions and route traces do not establish controller feel or prove that every player will notice the route.
