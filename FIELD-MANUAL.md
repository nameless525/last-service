# Last Service · 終電 · 7.0

At 23:59, everyone who heard the evacuation order turned. Rail rescue officer Rin Akiyama sees two flashes on the track signal, a pause, then one more. It’s the knock her sister Nao used when she forgot her key.

[Install on Mac or Windows](README.md#install) · [Watch the trailer](https://nameless525.github.io/last-service/) · [Controls](captures/guide.png) · [Infected](captures/bestiary.png) · [Arsenal](captures/arsenal.png) · [Elites](captures/elites.png) · [Bosses](captures/bosses.png) · [Visitors](captures/visitors.png) · [District hunters](captures/new-hunters.jpg) · [Rescues](captures/rescue.png) · [Portraits](captures/infected.jpg) · [Case Files](captures/casebook.png) · [All six layouts](captures/layouts.jpg) · [Playtest notes](PLAYTEST.md)

![The six opening plazas, from Tsukishiro Station to Hoshimi](captures/districts.jpg)

**Content note** — Blood, gore, body horror, clustered holes, teeth, distorted faces, sudden close encounters, loud sounds and flashing combat effects. Use **V** in a menu to hide gore effects and reduce scares and flashes and **M** to mute. The [opening](captures/intro.png) includes a spoken announcement. Character dialogue appears in subtitles and the Signal Log.

## Catch the last train

[Install the game](README.md#install) and launch **Last Service** from the Windows Start menu or the Mac Applications folder. Both builds play offline. The game supports the **--fullscreen** launch option. The installers, Blender catalog and trailer are on the [release page](https://github.com/nameless525/last-service/releases/latest).

**Play starts in [first person](captures/first-person.png).** Press **C** during play to switch to the [shoulder camera](captures/third-person.png). Press it again to return. The choice lasts for the session. To start in third person, launch with the **--third-person** flag.

Select **New Run** or **Horde Run** and use **← / →** to choose your first district. In **Daily Run** the starting district and seed change at midnight UTC. The daily starts with ten reserve shells, an early wave and a Swarm or Runners modifier.

In **New Run**, follow the sisters over six nights. Nao is driving a hospital train. Cut the tower broadcast out of each district by bypassing three terminals. Every bypass brings a message in on the track signals. To read it again, pause with **Esc**, press **C** for the [Signal Log](captures/log.png) and turn pages with **A/D**. After the sixth departure, the route reshuffles for further rescue runs.

1. Hold **Tab** to find the three amber power terminals. Two are at street level and one is on a roof. You can tackle them in any order. The clock keeps running while the map is open.
2. Stay beside a terminal until its alarm trips. On the first activation, kill three infected while **you** are within 14 m. At the second, kill the marked [Hound](captures/hound.png). At the third, kill a marked Ram, Matron or Bellman. The fights follow activation order, so you can decide which one to take on the roof. Return within 2.35 m to finish the charge. A terminal needs 1.45 seconds of contact in total. Leaving preserves your progress, and the other terminals stay locked until you finish. Each completed defense grants ammunition, 25 charge and a pulse that pushes the crowd back.
3. After the first defense, you can leave the terminal route. Deliver a radio call to restore another terminal or kill both incoming hunters and take their Signal Key to finish the last one. You can combine these alternatives.
4. Kill the district boss and follow the exit marker to the station. Target the glowing core. At half health the boss accelerates and readies another attack.
5. Pick one of three upgrades from a pool of twelve. The train takes you to a new district. Keep your upgrades until the end of the run.

Each district covers **240 × 240 metres**, including the buildings. The route visits all six before reshuffling. Streets, building heights, vehicle cover, hazards, supplies, launch pads and terminals vary with the seed. The streets and rooftops are playable. Buildings have solid interiors. Overhead decks have a solid top and underside. You can run underneath or climb from an exposed edge. Watch your head under a low span. Small decorative edges and the outline of the Ferris wheel use simplified collision shapes.

## Two ways off the terminal route

**Answer a call.** Hold **Tab** after the first defense. Stand within 2 m of a green radio for 0.65 seconds. Take its cargo to the matching beacon. A failed delivery resets the cargo. Starting another defense cancels the current delivery. Complete one rescue per night for 500 points and power at the farthest remaining terminal from the drop. **A** restores up to 35 HP. **B** supplies up to 12 shells and a reserve magazine for each owned field weapon. The crew you help changes the dialogue in [the departure scenes](captures/departure.png) and the account of the evacuation.

**Hunt the hunters.** Each of the first two power restorations calls a hunter, including power from the crew. Kill both before starting the last defense. The second death drops a brass Signal Key. Get close and stop beside it for 0.45 seconds to restore the last terminal and call the boss. If it dropped under your boots, step away first. The [map](captures/map.png) marks the key if you want to resupply before using it.

| District | Delivery condition | First hunter | Second hunter |
| --- | --- | --- | --- |
| Tsukishiro | Beat the train clock | Muzzle feints. Save your dodge for the pounce. | Knell strikes five lanes in order. Jump the fingers. |
| Kasumi | Jump through the blue wave | Slicker leaves a decoy. Move off the mark. | Break Tenant’s tongue pull behind cover. |
| Higan | Reach the beacon without firing | Sidestep once Vesper’s beam locks. | Leave Pall’s snare and shoot the face in the hem. |
| Shirogane | Deliver the vial without taking damage | Watch Auntie. Reload behind cover. | Shoot Brood in the face before it hatches. |
| Kurogane | Dash through the arc gate | Jump over Skim’s low charge. | Stay off Ossuary’s acid and shoot past the shell. |
| Hoshimi | Catch the moving spotlight | Reverse after Pelt’s first hop. | Move clear of all three of Bisque’s doll mines. |

Each resident in the table stays in its home district. When a night starts, each slot draws a resident two times in three or one of the other hunters listed [below](#other-possible-visitors). For the ten slots in the next table, an independent one-in-three draw can replace that choice with a hotel guest. Every substitution counts toward the Signal Key. The total number of required fights stays the same.

### The hotel guests

Open **Field Guide → 9** for the [Visitors](captures/visitors.png). **6** opens all 58 cases. The [ten hotel guests](captures/hotel-guests.jpg) occupy the last ten entries.

| District | First signal | Second signal |
| --- | --- | --- |
| Tsukishiro | **Porter** opens four mouths in succession. Move off the mark before the key drops. | **Threshold** grips the door with a row of hands. Slip behind it before it slams. |
| Kasumi | **Baggage** unlatches the cases from below. Sidestep the rush. | **Drain** spits a line of hair. Dodge sideways or dash to break the snare. |
| Higan | Usual draw | **Brocade** folds back on itself. Jump when the mouth rolls forward. |
| Shirogane | **Linen** restores the pack. A shot to her face interrupts the heal. | **Lullaby** compresses its springs. Jump at the release. |
| Kurogane | **Voyeur** brings its lens into focus. Turn away or get behind cover. | **Heir** bites down and sends out delayed rings. Move into the gap. |
| Hoshimi | **Operator** lifts six receivers in pairs. Cross back after dodging the first shot. | Usual draw |

## After midnight

The [street plans](captures/layouts.jpg) use six different generators. Each district has its own music and a recurring hazard with seeded timing, direction and placement. The first warning can appear after 18–32 seconds of active play. Climbing or standing on an unfinished terminal delays it.

| District | Routes | Listen for | Counter |
| --- | --- | --- | --- |
| Tsukishiro | Short shopping alleys underneath the viaduct | Wheels on steel | Get out of the express lane. |
| Kasumi | Parallel wharves and open loading yards | Fog horn | Jump the surge. |
| Higan | Three terraces and staggered gates | Temple bell | Keep moving as the blooms follow you. |
| Shirogane | Interlocking courtyards and ambulance lanes | Monitor alarm | Dash across the scan. |
| Kurogane | Production lines and tight switchbacks | Pressure release | Leave the vent markers. |
| Hoshimi | A ring road and radial arcades | Grinding machinery | Move between the turning spotlights. |

**Threat** starts at 1. It gains one point per 165 seconds and 0.68 per new night. Above 4, threat rises at 62% of that pace. Horde adds 0.6 after scaling. Larger packs arrive more often, and newly spawned enemies get tougher. Each district has its own opening formation, leaders and escorts. Each group of four waves includes a lighter patrol. From threat 4, some full waves add a second specialist. When health is low, during terminal defenses or in a dense crowd, the next pack may shrink or wait.

**Horde Run** starts at an extra 0.6 threat with 21 infected, a full discharge meter, a knockback dodge and a shell refund on headshot kills. For an opening, let the first ranks close, press **X** and take a cyan launch pad out of the plaza.

Each mode keeps a local best in `~/Library/Application Support/Sapphire/Last Service/` on macOS or `%APPDATA%\Sapphire\Last Service` on Windows. Ending a run from pause records the score. There is no mid-run save.

## Controls

| Action | Input |
| --- | --- |
| Navigate and select | Mouse and click, or W/S or ↑/↓ and Enter |
| Change district or Field Guide page | A/D, ←/→ or click the arrows |
| Move and look | WASD and mouse, or arrow keys to look |
| Switch between first and third person | C during play |
| Jump | Tap Space. Release before the next jump. |
| Vault, climb and pull up | Hold Space and move into cover or a wall |
| Launch | Run across a cyan pad in the desired direction |
| Dodge or air dash | Shift plus a direction, or Shift alone to go forward |
| District map | Hold Tab |
| Aim and fire | Hold right mouse or E to aim. Left mouse or F fires. |
| Select a weapon | 1–6 for owned weapons, or Q to cycle through them |
| Reload | R loads a magazine or individual shotgun shells. Fire to interrupt if rounds remain. |
| Discharge | X at full charge |
| Choose an upgrade | 1, 2 or 3, or select it in the menu |
| Skip a cinematic | Space, Enter, Esc or left click |
| Pause and resume | Esc. Use ←/→ on Mouse Speed to adjust sensitivity. |
| Signal Log | Pause, then C. A/D to turn pages. |
| Toggle sound | M |
| Hide gore and reduce scares and flashes | V in a menu. Keeps distant silhouettes and disables the close apparitions. Enemy attacks, impacts and some flashes remain visible. |

## When the street closes in

Crowds can pin you against walls and block alleys. Vault cars, land on roofs or air dash across a gap. Watch the roof edge for Spiders and the landing point of a Leaper. Three hunters can follow you across elevations. A Harrier circles above the street and dives. A Mantis scales the wall and slashes twice. A Mourner blinks to your flank and leaves a delayed strike at your last position. During a blackout, turn toward the sound and use the shoulder lamp to find the attacker.

The **Field Guide** covers controls, sixteen standard infected, six guns, three elites and six bosses on pages 1–5. **7** opens the [hunter guide](captures/hunters.png). **8** shows [rescue rules](captures/rescue.png).

Press **6** in the guide for [Case Files](captures/casebook.png). Browse the 58 portraits, including the [original 48](captures/infected.jpg) and [ten hotel guests](captures/hotel-guests.jpg), with **A/D** and press **4** for the clickable index. Use **↑/↓** to jump twelve places. Hold **W/S** or drag to rotate. Press **1** for a portrait, **2** for the [full model](captures/inspect.png) or **3** for the profile. **Esc** returns to the guide. Opening it from pause keeps your run frozen.

### Other possible visitors

The first and second signal columns below list the [alternate hunters](captures/nightmares.jpg) for each signal. A further visitor can replace a reinforcement wave between the first and third. It waits for you to finish a climb or for another nearby creature to finish its attack. These creatures can be killed for merit. A roamer never counts as a signal hunter.

| District | First signal | Second signal | Possible visitor |
| --- | --- | --- | --- |
| Tsukishiro Station | Hart | Seraph | Hush or Rat King |
| Kasumi Docks | Lure | Maw | Medusa or Rat King |
| Higan Shrine | Hart | Seraph | Hush or Medusa |
| Shirogane Hospital | Choir | Maw | Hush or Crooked |
| Kurogane Works | Lure | Procession | Crooked or Rat King |
| Hoshimi | Choir | Procession | Medusa or Crooked |

| Infected | Warning and counter |
| --- | --- |
| Seraph | The eyes in its wings open. Look away as the halo closes. |
| Maw | The spider locks its tongues onto a line. Sidestep or take cover before it pulls. |
| Procession | Linked faces lift above a row of hands. Sidestep the charge and jump the wave. |
| Hart | When the antlers reach for you, leave the circle before the hands close. |
| Lure | A human face looks out between the teeth. Break sideways out of the pull before the jaws snap shut. |
| Choir | The heads on either side of the still face scream. Jump or dodge twice. |
| Hush | A finger rises to its lips. Stop shooting until the ears fold. If you fired, get behind solid cover. |
| Medusa | The floating bell marks three strikes. Leave the marks or get under a roof. |
| Crooked | The upside-down face dips before she rushes. Jump the sweep or move sideways. |
| Rat King | A swarm spills from under the porcelain mask. Clear its path or jump over it. |

### Fighting at street level

Watch a Ghost to make it hesitate. Walkers sometimes stop before lunging. The Hound can climb, cut off a straight sprint and pounce. When its warning starts, change direction or put solid cover between you and its claws. A stranded marked enemy can reappear nearby with its wounds intact.

The reticle sets the shot direction without aim correction. Cover can stop a shot even if the camera can see around the corner. Aiming narrows shotgun spread and reduces look sensitivity.

| Target | Unupgraded pistol at close range | Tactic |
| --- | ---: | --- |
| Torso | 33 | Three body hits drop an opening Walker with 78 HP. |
| Head | About 104 | A single headshot can kill a fresh Walker. Tougher enemies survive. |
| Legs | About 18 | Slow pursuit by 45% for 1.9 seconds, or 0.85 seconds on bosses and elites. |
| Amber core | About 78 | Aim at the cores on bosses, elites, Spitters, Bloaters, Medics and Crushers. |
| Front plate | About 16 | Circle a Warden, Brute or Crusher for a cleaner shot. |
| Bulwark shield | 0 | Shoot above or below the shield or flank it. |

You start with **shotgun and pistol**. Hold **Tab** to find four glowing cases. One is in the opening plaza. Look along the streets and above them for the others. Walk within 1.7 m with a clear line of sight to claim the gun, a loaded magazine and one spare. Guns stay with you until the run ends. Unclaimed guns can be found on subsequent nights.

Each gun keeps its own ammo count. Resupply at a terminal or pick up a yellow ammo crate. Empty reserves and an empty magazine trigger a switch to the pistol.

| Key | Weapon | Capacity | Close torso damage | When to use it |
| --- | --- | ---: | ---: | --- |
| 1 | Shotgun | 6 | 126.5 across ten pellets | Clear the mouth of an alley or interrupt a rush. |
| 2 | Pistol | Unlimited | 33 | Pick off isolated targets without spending supplies. |
| 3 | Carbine | 24 | 29 | Fire short bursts down a street. |
| 4 | Marksman | 6 | 74 | Scope a rooftop. A head hit deals 4.25× base damage before defenses. |
| 5 | SMG | 34 | 17 | Strafe while firing at close range. |
| 6 | Hand cannon | 5 | 89 | Break an elite attack with a critical hit. It retains 94% damage against a front plate. Shields still stop it. |

The pistol has unlimited ammunition and loses damage beyond 23 metres. Each shotgun shell sends ten independently traced pellets. It can kill with a close chest hit, but damage drops beyond five metres and stray pellets can miss or strike armor. A concentrated leg shot can slow a target while leaving it alive.

### What happens on a kill

The [impact sequence](captures/impact.jpg) shows a shotgun kill. Blood follows the incoming hit and can mark solid surfaces or spread on the ground. Corpses stop attacking and free their places in the crowd immediately. A hit to one shoulder can turn the body, while a close shotgun blast can lift it off its feet. The [ragdoll](src/ragdoll.rs) blends a physics-driven root and five damped joints with a collapse pose for the creature. Bodies can hit walls and land on roofs. This is a hybrid simulation with simplified contacts. At 1.2 seconds a [wave of ash](src/wither.rs) starts to eat through the posed mesh, including props. The body is gone by 2.35 seconds.

### Combat rewards

Earn **12 merit** once each night for a bonus that lasts to the end of the run. The reward cycles through +6% damage, 8% shorter reloads and +10% precision. Walkers and Runners count for 1, other ordinary infected for 2, elites and the marked Hound for 4, and district bosses and the ten new creatures for 6.

Each night, kills can drop at most four ammo boxes and two kits. The odds favor kits below 35% health. Headshot refunds stop after eight shells. Blood Lily gives 3 HP for a head or core kill, and Higan’s bonus includes [barrel kills](captures/explosion.png). Together they restore at most 30 HP per night. Street supplies and terminal rewards are separate.

A perfect dodge puts the infected in slow motion for 1.6 seconds. Perfect dodges, damaging gun hits and terminals build charge. Discharge reaches eight metres before upgrades. Solid cover blocks the blast. Explosive barrels chain within 6.5 metres and can hurt you. Keep kills less than 3.5 seconds apart without taking damage for a multiplier up to 8×.

## The last terminal

Each district has its own boss. All six have hardened skulls. Hit the amber core for reliable damage, particularly with the marksman rifle.

| District | Boss | How to survive |
| --- | --- | --- |
| Tsukishiro Station | The Brute | Jump the advancing shock wave and watch for a second lane when enraged. |
| Kasumi Docks | Undertow | Dodge diagonally away from the crossing currents before they pull you back. |
| Higan Shrine | [The Widow](captures/widow.png) | Move until she commits to a pounce, then slip between the petals. |
| Shirogane Hospital | The Director | Clear nearby infected to deny healing. The second beam crosses the first. |
| Kurogane Works | Furnace | Sidestep the charge and use the opening when it hits a wall. Stay off the fire trail. |
| Hoshimi | Ringmaster | Find the missing seat in the closing carousel, then move again as the gap rotates. |

Elites can appear before the boss. Red diamonds mark them on the map. Sidestep the **Ram** and jump the shock wave. The **Matron** surrounds you with nests that hatch Spiders. The **Bellman** sends two rings of delayed strikes across the street.

## Optional challenges

Each award grants 1,500 points and a bonus for the rest of the run, once per night. Hold **Tab** to check progress.

| District | Challenge | Bonus |
| --- | --- | --- |
| Tsukishiro Station | 8 headshot kills | 20% more critical damage |
| Kasumi Docks | 3 gun kills while airborne | Faster dodge recovery |
| Higan Shrine | 2 perfect dodges | Recover 1 HP per kill |
| Shirogane Hospital | 6 leg hits | 20 more maximum HP |
| Kurogane Works | 6 blast kills | 1 extra metre of discharge range |
| Hoshimi | 8× kill combo | 15% faster fire rate |

## Build

This project uses a pinned Git submodule for [Sapphire](https://github.com/nameless525/sapphire/tree/0d3897b427c601406e8dc3f9cb594137131d6c76) under `sapphire/`. The game uses local path dependencies. The upstream engine tree is unchanged. Its [MIT license](https://github.com/nameless525/sapphire/blob/0d3897b427c601406e8dc3f9cb594137131d6c76/LICENSE) is also in the app bundle.

Clone the game with Git. The sparse checkout below fetches just the engine crates and top-level files. If you downloaded the GitHub source archive, open the extracted folder and start with the third command.

```sh
git clone https://github.com/nameless525/last-service.git
cd last-service
git clone --filter=blob:none --no-checkout https://github.com/nameless525/sapphire.git sapphire
git -C sapphire sparse-checkout set --cone crates
git -C sapphire checkout --detach 0d3897b427c601406e8dc3f9cb594137131d6c76
```

### macOS

The Mac build uses macOS, Apple Silicon, Metal, Xcode command line tools, CMake and Rust 1.99.0 via rustup. SDL3 builds from source. The first build needs access to Cargo dependencies. The bundled game needs none of the development tools.

```sh
cargo test --locked -- --include-ignored
cargo build --locked --release
tools/bundle
codesign --verify --deep --strict "Last Service.app"
```

For a short windowed check, the following command injects controls through the desktop input layer and exits after 120 presented frames. Append `--district 5 --horde` for the Hoshimi crowd test. District numbers start at zero in the order shown above. These checks do not modify records.

```sh
open -n -W --stderr /tmp/last-service.log "Last Service.app" --args --smoke --controls --silent
cat /tmp/last-service.log
```

To package the signed app and test a fresh installation in a temporary Applications folder, run the following from the project folder.

```sh
python3 -m venv target/macpack/env
target/macpack/env/bin/python -m pip install -r packaging/macos/requirements.txt
target/macpack/env/bin/python packaging/macos/installer.py --all-districts
```

### Windows x64

Install Rust via rustup with the MSVC host, Visual Studio C++ build tools, Windows SDK, CMake and NSIS 3. Use PowerShell at the project root. Build SDL and the Rust executable against the same static runtime.

```powershell
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
$env:_CL_ = '/MT'
cargo build --locked --release
./packaging/windows/build.ps1
```

The installer is in `dist`. The [Windows workflow](.github/workflows/windows.yml) shows how to test setup, repair, gameplay and removal in a clean Windows account. The test owns its temporary installation and removes it afterwards.

## Rendering and sound

- [Desktop host](src/host.rs) uses Sapphire's platform events, fixed-step driver and RHI. [Combat](src/game.rs) uses the engine's seeded random streams and math at 60 ticks per second.
- [Renderer](src/render.rs) records reflection, scene, bloom and composite passes through Sapphire's frame graph. [WGSL shaders](src/film.wgsl) provide the character shading, wet reflections, rain, depth of field and color treatment. The normal 3D pass is capped at 1920 × 1080 and uses 4× multisample anti-aliasing on supported hardware. The composite pass draws the interface at the window's pixel resolution.
- [Presentation](src/presentation.rs) interpolates movement between 60 Hz simulation steps. [Enemy strides](src/gait.rs) follow distance traveled. The [first-person rig](src/hero/view.rs) shares the combat camera with the sight ray. Aim, shot events and recoil use the current simulation tick.
- [District generation](src/district.rs) supplies cover, navigation and rooftop heights to [traversal](src/motion.rs) and [enemy pursuit](src/horde.rs).
- [Buildings](src/districts.rs), [landmarks](src/landmarks.rs), [streets](src/terrain.rs), [station](src/station.rs), [hero](src/hero.rs), [infected](src/infected.rs) and [effects](src/effects.rs) are built and animated in Rust. No art, music, models or sample scenes from the Sapphire repository are used.
- The [cast](captures/blender-cast.jpg) and [Rin](captures/blender-rin.jpg) use detail meshes made with Blender MCP alongside the runtime rigs. Source scripts and baked meshes are included. The game runs without Blender. For a neutral-light inspection, see [rig-review.py](tools/rig-review.py). The review reimports the same posed vertices used in the engine. View the [wings and shells](captures/blender-detail-37.jpg), [human mimics](captures/blender-detail-41.jpg) [last four district hunters](captures/blender-detail-45.jpg) and three groups of hotel guests ([1](captures/blender-detail-49.jpg), [2](captures/blender-detail-53.jpg), [3](captures/blender-detail-57.jpg)) under neutral lighting.
- The built-in ImageGen tool produced the [title illustration](assets/art/title.png) and [app icon](assets/art/icon.png). The [exact prompts](assets/art/prompt.txt) are included. The interface and signs use a baked glyph atlas from macOS system typefaces. [Font tooling](tools/fonts.py) requires Pillow only when regenerating the atlas.
- Sound generated the score, atmosphere and effects. [Audio notes](assets/audio/notes.md) describe the edit. The live mixer uses Kira. Impacts reuse the low percussion of the explosion effect.

## Inspect the models in Blender

The separate [Blender catalog](https://github.com/nameless525/last-service/releases/download/v7.0.0/Last-Service-Cast.blend) has 59 posed mesh objects, including Rin. The **Hotel guests** collection holds the ten new arrivals. Select a mesh and use Frame Selected to see the face up close. The sheet normalizes heights for comparison. Each object has its original dimensions in metres and its Case Files number under Custom Properties. Sheet numbers are export identifiers. The running game animates the models in Rust. The catalog contains static poses.

To rebuild the catalog, run the export test at the project root. Open a disposable, empty background Blender instance for the second command. The script refuses to overwrite an existing catalog.

```sh
cargo test --locked export_rigs -- --ignored
blender --background --factory-startup --python-expr 'import bpy; bpy.ops.wm.read_factory_settings(use_empty=True)' --python tools/figure-catalog.py
```

## Reproduce the trailer

The [director](src/director.rs) stages the cast in-engine. Close-ups use posed performances. The action uses the combat simulation and scripted player inputs. The film runs 60 seconds at 2304 × 964, 60 fps, with H.264 video and stereo AAC. The HUD is hidden. The rooftop leap and closing focus pull are sampled at the output frame rate. The [Operator](src/director/switchboard.rs) links a watch, a rotary dial and a call that returns after the title. Expect sudden sounds, gore and close camera moves. The game’s reduced-effects setting does not affect the trailer.

The [capture tool](src/export.rs) requires a graphics device. To rebuild the film, install FFmpeg with libx264, ffprobe and Python 3 with NumPy, then run the following commands from this directory. These replace the existing capture and final trailer.

```sh
target/release/last-service --capture --supersample --width 2304 --height 964 --fps 60 --seconds 60 --out captures/raw.mp4
tools/finish-trailer
```

On macOS, run [`tools/share-trailer`](tools/share-trailer) after finishing the film to export both Discord cuts into `dist/`. The script uses two-pass H.264, checks the 20 MB and 10 MB size targets, and decodes both files to check for stream errors. You can also start from the [original trailer](https://github.com/nameless525/last-service/releases/download/v7.0.0/Last-Service-Trailer-Master.mp4) saved as `Last Service - Gameplay Trailer.mp4` in the project root.

The capture renders the world at twice the output dimensions and records game events in `captures/events.tsv`. The finishing script mixes the action cues with rain, breathing, metalwork and the original trailer score. See the [shot selection](captures/print.jpg). For a single frame use `--still` with a time in seconds. Use `--proof` to render a series of frames at a fixed interval.

```sh
target/release/last-service --capture --play --horde --district 2 --supersample --still 0.85 --out captures/horde.png
target/release/last-service --capture --play --map --still 0.5 --out captures/map.png
target/release/last-service --capture --guide --codex --still 0.5 --out captures/bestiary.png
target/release/last-service --capture --width 2304 --height 964 --still 24.35 --supersample --out captures/explosion.png
target/release/last-service --capture --guide --case 40 --still 0.65 --out captures/casebook.png
target/release/last-service --capture --intro --still 7 --out captures/intro.png
target/release/last-service --capture --departure 6 --still 7 --out captures/departure.png
target/release/last-service --capture --proof 0.5 --width 640 --height 360 --out captures/proof
```
