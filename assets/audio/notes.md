# Last Service audio

Sound supplied the original music, ambience and source effects. The final game cues include edited layers and variations. The files are 48 kHz, little-endian 16-bit PCM WAV. Music and ambience use stereo. Effects use mono for positioning.

## Trailer

The new 60-second score is in **switchboard.wav**. The cut uses 135 events recorded from the action simulation, alongside hand-timed sounds for the close-ups. The score starts under the train, drops out for the return call and picks up its final downbeat at the title. The mix is limited before AAC encoding.

| Seconds | Picture and sound |
| --- | --- |
| 0–9 | Train, watch, rotary dial and the first call |
| 9–14 | Threshold at the door, slam, then the shotgun rack |
| 14–25 | Two shotgun reports, the case latches, rooftop leap, Drain and the explosion |
| 25–30 | Key ring, forced smile, mattress springs and shutter |
| 30–35 | Breath in the left ear, Hush to the right and Brocade’s bite |
| 35–45 | Heir, Seraph, automatic fire, Muzzle and the discharge |
| 45–49.5 | Falling body, shotgun volley, Pelt and Tenant |
| 49.5–60 | The Operator answers, title, receiver click and the last attack |

## Enemy voices

Each identity has a separate mono cue. The calls were cut, retimed and layered from original Sound effects made for Last Service. Some share source material. The game mixes by direction, range and priority. Hush’s warning takes priority over crowd calls during its listening window.

| Files | Encounters |
| --- | --- |
| foe00–foe24 | Original 25 archetypes in [game order](../../src/game.rs) |
| foe25–foe27 | Seraph, Maw, Procession |
| foe28 | Marked Hound |
| foe29–foe31 | Hart, Lure, Choir |
| foe32–foe35 | Hush, Medusa, Crooked, Rat King |
| foe36 | Vesper. Wing noise layers with a reversed vocal tail. |
| foe37 | Ossuary. A heavy landing, metallic friction and a slow throat rattle. |
| foe38 | Muzzle. Overlapping growls cut by a dry snap. |
| foe39 | Bisque. A spring mechanism, ringing and reversed laughter. |
| foe40 | Auntie. Two slightly displaced versions of a laugh. |
| foe41 | Brood. Rustling and scuttling at two rates. |
| foe42 | Tenant. The inner and outer mouths vocalize together. |
| foe43 | Pall. A breath swells backwards through cloth. |
| foe44 | Pelt. Two landings and a skittering laugh. |
| foe45 | Skim. A scrape, impact and low hiss. |
| foe46 | Knell. A sequence of five joint snaps above the low call. |
| foe47 | Slicker. Filtered radio, reversed laughter and a close exhalation. |
| foe48–foe52 | Porter, Baggage, Brocade, Voyeur and Linen |
| foe53–foe57 | Drain, Lullaby, Operator, Threshold and Heir |
| attack48–attack57 | Short attack cues for the same ten guests in order, spatialized independently from the longer calls |
| splatter | Close impact layer for hit confirmation |

Sound blocked the requested Lullaby and wet impact takes. The replacement cues were edited from other original Last Service sounds.

## Broadcast and apparitions

The station order in `order.wav` is an original English announcement generated with Sound. The family dialogue is subtitled. Two new effects reels supplied the recordings for `knocks`, `exhale`, `impact`, `carrier` and `clasp`. The game uses them for the family signal, apparitions, radio and coupling pin. The close scare cues follow the reduced-effects switch. The story’s knock and broadcast remain audible.

## District audio

The music player preloads the incoming loop on a worker and crossfades over 1.5 seconds. Each new district recording has a 1.32-second equal-power overlap baked into the loop. The incident cues play once when the visible warning starts. Hoshimi combines the slowed metallic squeal with the platform scrape.

| Location | Score | Length | Incident |
| --- | --- | ---: | --- |
| Station | combat.wav | 60.80 s | Wheels braking |
| Docks | combat1.wav | 40.68 s | Fog horn |
| Shrine | combat2.wav | 40.68 s | Temple bell |
| Hospital | combat3.wav | 40.68 s | Monitor and electrical failure |
| Works | combat4.wav | 40.68 s | Steam release |
| Midway | combat5.wav | 40.68 s | Dragging metal |

## Game loops

Loop each entire file. Their ends already crossfade into their openings. Use a short volume ramp when first starting or stopping playback.

| File | Seconds | Integrated loudness | Sound |
| --- | ---: | ---: | --- |
| combat.wav | 60.80 | −16.7 LUFS | Driving strings, mechanical percussion and a repeating bass figure |
| dread.wav | 29.50 | −20.5 LUFS | Night wind through steel girders, distant groans and creaks |
| rain.wav | 36.50 | −27.4 LUFS | Rain on the canopy, drips and distant thunder |

## Effects

The edits trim lead-in silence, preserve tails and set peaks between −4 and −2 dBFS. The pistol layers two Sound takes. The isolated mechanism from the first take also serves as a UI cue.

| File | Seconds | Sound |
| --- | ---: | --- |
| armor.wav | 0.51 | Sharp steel clang with a short ricochet tail |
| boom.wav | 2.65 | Explosion followed by falling debris |
| carbine.wav | 0.56 | Short, sharp report with a mechanical snap |
| click.wav | 0.37 | Dry metallic click |
| dash.wav | 0.74 | Wind rush peaking about 0.2 seconds into the move |
| growl.wav | 1.82 | Infected attack roar |
| howling.wav | 3.45 | Deep beast roar rising into a sustained shriek |
| land.wav | 0.78 | Boot thud layered with a second Sound take of a puddle splash |
| launch.wav | 0.78 | Launch pad air burst and rising zip |
| magnum.wav | 1.33 | Heavy revolver blast reinforced by a slowed, low-pass filtered layer of the rifle shot |
| pickup.wav | 0.55 | Glassy confirmation chime |
| pistol.wav | 1.42 | Sharp report with a street echo |
| reload.wav | 0.54 | Two mechanical clacks about 0.2 seconds apart |
| rifle.wav | 1.42 | Marksman rifle crack with a rolling outdoor echo |
| shotgun.wav | 1.53 | Low blast with a short reflection |
| smg.wav | 0.165 | Suppressed pop layered with a sped-up carbine report for rapid fire |
| stalk.wav | 1.36 | Skitter and a sudden, close rasping hiss |
| warning.wav | 0.58 | Rapid electronic hazard alarm |
