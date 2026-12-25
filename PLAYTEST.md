# Last Service 7.0 · Playtest notes

## Release verification

| Installer | Verified on | Evidence |
| --- | --- | --- |
| Apple silicon DMG | Apple M5 · Metal | [12 installed launches](captures/desktop.txt) · Escape and Horde in every district |
| Windows x64 Setup | GitHub-hosted Windows Server 2025 · DirectX 12 software rendering | [Installer run](https://github.com/nameless525/last-service/actions/runs/51736018075) · [Six district captures](captures/windows.jpg) · [Escape and Horde controls](captures/windows.txt) |

Windows Setup ran twice in silent mode on a clean account. The second pass repaired a deliberately changed file. All 112 payload hashes, desktop and Start shortcuts, and the uninstall registration matched. The installed copy ran outside the checkout. Each district produced a distinct 960 × 540 image. Two windowed runs presented 120 frames each with movement, combat, jumping, dashing, map input and camera switching. Uninstall removed the application and shortcuts and preserved the save marker. The [Windows packaging revision](https://github.com/nameless525/last-service/commit/08a3535) corrects the temporary NSIS output filename after the original Mac release. The game source is identical.

Both platforms decoded 105 audio files during startup with playback muted. The checks do not measure physical speaker output, end-user download warnings, interactive wizard clicks or gaming GPU performance on Windows. Apple notarization and Windows publisher signing are not included.

## Gameplay checks

The desktop checks exercise installed copies with scripted mouse and keyboard controls. Separate 60 Hz simulations cover the full routes, using a controller that can read positions, hazards and attack progress. It has faster reactions and more information than a new player.

- **305 tests passed** with ignored suites enabled. Strict Clippy passed. The tests include motion, combat, enemy geometry, sound routing, camera clearance, map generation, delivery rules, chapter changes and menu navigation.
- **102 simulated nights cleared.** The [trial log](captures/trials.txt) includes 36 standard and Horde openings, 36 nights across six continuing runs, 12 crew runs, 12 first-person routes with hotel guests and six more runs combining a crew and the Signal Key. Across the regular openings, clears took 65.2–88.7 seconds in Escape and 67.6–87.2 in Horde.
- The six continuing runs went from a median of 36.5 kills on night one to 76.5 on night six. Median threat at the end of those nights went from 1.5 to 5.8. The controller avoided most attacks. Its clear rate measures feasibility. It cannot predict how often people will die.
- All 57 base enemy types appeared. The marked Hound has its own case, model and voice and shares an internal type with Mantis. Seed 23 reached all ten hotel guests in both modes, across six districts. Each new hunter completed an attack in a separate replay with return fire withheld. In a paired run, Hush punished one pistol shot and stayed quiet when the player held fire.
- **12 packaged desktop runs** across both modes tested the guide, start, shotgun, pistol switch, movement, map, jump, dash, the Signal Log and both camera switches. The [Mac installer test](packaging/macos/installer.py) verified the DMG, Finder layout and Applications shortcut, copied the app to an empty Applications folder, ejected the image, and checked the signature and architecture. All twelve launches passed via LaunchServices on Apple M5 with Metal, including decoding 105 audio files per run. [Presentation and control logs](captures/desktop.txt) record 120 frames per run. This is a startup check, too short to establish minimum frame rates.
- Kill rewards have per-night limits on kits, ammo drops, healing, shell refunds and the merit bonus. A separate rush test with the trigger disabled checks that sprinting to the first terminal cannot advance it.

| District | Separate timed input route | First escape, seed 727 | Rescue and key, seed 379 |
| --- | --- | ---: | ---: |
| Tsukishiro | Fire the shotgun, turn back and climb to a 15 m roof | 79.8 s | 30.13 s |
| Kasumi Docks | Draw the pistol, climb a wall and fire while retreating | 73.5 s | 39.85 s |
| Higan Shrine | Break contact and turn toward a launch pad | 71.4 s | 49.62 s |
| Shirogane Hospital | Discharge into the crowd, climb and aim down in Horde | 85.4 s | 45.92 s |
| Kurogane Works | Cross the production line and dash through a switchback | 77.2 s | 60.20 s |
| Hoshimi | Discharge, dash and land beside the pack in Horde | 65.2 s | 40.60 s |

The two time columns use different seeds and routes. Each of the last six runs raised a single defense alarm, rescued a medic, claimed a [Signal Key](captures/key.png), killed the boss and reached the train. See the separate [input route captures](captures/routes.jpg), [recorded controls](captures/routes.tsv) and [six street plans](captures/layouts.jpg).

## Character and film checks

- Inspected the [ten hotel guests](captures/hotel-guests.jpg) under game lighting and checked [59 Blender poses](captures/blender-cast.jpg), including Rin. The ten new meshes contained 31,998–37,936 triangles at close range in these samples. They had no non-finite vertices, collapsed triangles or zero normals. The [geometry report](captures/geometry.tsv) measures the raw export. Some older rigs have tiny or collapsed faces at the seams and Medusa has 48 zero normals. The Blender import now omits collapsed faces and repairs missing normals.
- The [shotgun sequence](captures/impact.jpg) shows the hit, fall and ash effect. Regression tests exercise wall impacts, rooftop landings, strikes to different parts of the body, individual weights, disintegration, the reduced-effects option and crowd limits. The hybrid ragdoll uses simplified contacts. A long appendage can still intersect scenery.
- Each of the 58 cases has a separate call. Ten extra clips mark the new attack releases. The station PA is spoken in English. The sisters’ lines use on-screen subtitles.
- The [trailer](captures/print.jpg) uses staged performances and combat in Sapphire. The regression tests sample camera clearance along the 60 Hz path, including posed triangles. The master and the 19.56 MB web trailer each have 3,600 frames, 60 seconds of video and a stereo AAC mix. The 9.51 MB cut keeps the same running time at 30 fps. Both smaller exports passed a full FFmpeg decode. The master has matching consecutive downscaled luminance frames only during four black pauses around 11.6, 52.9, 57.5 and 59.4 seconds. The main mix measured −12.9 LUFS integrated and −1.1 dBTP true peak. These checks cannot exclude every possible visual intersection.

## Horror direction

The [realism consistency study](https://www.sciencedirect.com/science/article/pii/S0010027715300755) informed the choice to pair a familiar human expression with an incompatible jaw, posture or animal body. A [study of appearance and movement](https://pubmed.ncbi.nlm.nih.gov/21515639/) prompted the delay between an infected character’s gaze and neck movement. [Research on approaching sounds](https://pubmed.ncbi.nlm.nih.gov/31606413/) informed the rising volume and changing direction of the marked pursuer's footsteps. These studies guided design choices. They did not test this game.

## Reproduce the tests

```sh
cargo test --locked -- --include-ignored
cargo test --locked trials -- --include-ignored --nocapture --test-threads=1
cargo build --locked
target/debug/last-service --capture --play --exercise --district 3 --seed 379 --rescue --still 27 --supersample --out target/rescue.png
target/debug/last-service --capture --play --exercise --district 3 --seed 379 --hunt --still 30.3 --supersample --out target/key.png
```

For the first-person guest sweep, use seed 23 with the rescue controller on districts 0–5. Run each district with and without Horde. For the previous shoulder-camera routes, pass the --third-person flag.

The debug-only `--exercise` switch sends the controller's actions through the game input structure. The release game does not include this controller.

## Replaying a shot

This command reproduces the [foundry explosion](captures/explosion.png) from the staged trailer. The second command replays the start of the Kasumi route from the pistol draw through the first shot in the earlier shoulder view.

```sh
target/release/last-service --capture --width 2304 --height 964 --still 24.35 --supersample --out target/blast.png
target/release/last-service --capture --play --third-person --district 1 --inputs '8,2;10,E;25,EF' --still 0.716667 --out target/docks.png
```

Each input segment contains a duration in 60 Hz ticks, held buttons and optional total horizontal and vertical mouse travel. J stands for jump, L for dash, E for aim, F for fire and T for the map. Normal movement keys and weapon numbers work directly. The [six recorded sequences](captures/routes.tsv) use the same format. These sequences were recorded with the shoulder camera. Include the --third-person flag. Use the district number with `--district` and include `--horde` on the two Horde routes.

## Coverage limits

The automated tests check specific seeds and routes. The desktop checks and time-stepped play do not cover every generated location or replace a human feel and accessibility pass. The smallest decorative trim and the Ferris wheel use simplified collision. Interiors are closed. The trailer uses staged in-engine action and camera moves. Gameplay sequences above run separately from the trailer director.
