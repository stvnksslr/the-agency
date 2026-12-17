# The Agency

## Negative Space · a playable investigation

It’s 00:38 on a rainy October night in 1998. The superintendent of Bracken House has found tenant organizer Mara Reed dead in apartment 2A. Someone borrowed the master key. Mara’s camera was still running. Work out who killed her and whether the evidence points to a supernatural cause.

[Play in your browser](https://stvnksslr.github.io/the-agency/) · [Play on Windows](<dist/The Agency/The Agency.exe>) · [Portable Windows ZIP](dist/The-Agency-Windows.zip) · [8-second arrival](dist/Arrival.mp4) · [45-second gameplay preview](dist/Bracken-House.mp4) · [Controls and hints](PLAY.md)

![Headlights reflect on the wet quay below the four illuminated stories of Bracken House.](screenshots/arrival.png)

In a desktop browser with WebGL 2, select **Start case** to begin with sound. Use a keyboard and mouse. Reloading the page clears your progress.

On Windows x64, extract the ZIP and open **The Agency.exe**. The executable includes the art, fonts and audio. Press **F11** for fullscreen. A graphics adapter compatible with Bevy is required.

The sedan crosses the bridge in the rain. As the investigator [steps out](screenshots/exit.png) and shuts the door, the camera pulls back into Survey. Press **Space** to skip the arrival or **Esc** to pause it. Holding **right mouse** or pressing **Q** during the arrival puts you straight into Witness.

| Arriving at Bracken House | On the quay |
| --- | --- |
| ![Water sprays from the tires as the sedan brakes outside the lobby.](screenshots/sedan.png) | ![The investigator grips the open driver’s door before pulling it shut.](screenshots/door.png) |

Walk around the [parked sedan](screenshots/rain.png) with **WASD**, follow the gold diamond to the [front doors](screenshots/street.png) and press **E**. Nell Ward is at the [lobby desk](screenshots/lobby.png). The mailboxes open a tenant directory. Use the elevator to visit the four stories and basement in any order.

| Explore in Survey | Aim in Witness |
| --- | --- |
| ![The investigator creeps up to a box of ammunition in 2B.](screenshots/survey.png) | ![Taking aim after collecting five rounds.](screenshots/witness.png) |

[Watch the 14-second shoulder view](dist/Witness.mp4). The camera follows the investigator as she [looks up in the rain](screenshots/shoulder.png) outside Bracken House. Inside 2A, she turns from the window to the tripod.

**Hold right mouse** or toggle **Q** to aim. **Left click** or tap **Space** to fire only while aiming. You can fire as the camera moves in. Releasing aim immediately stops firing and returns you to Survey. Turn with the mouse or arrow keys while walking in Witness. **T** switches between the smooth move and instant cuts. Instant mode also skips the arrival and disables lightning.

You start with **seven rounds loaded and fourteen spare**. Press **R** to [reload on the move](screenshots/reload.png). Three brass cartridges mark a supply box in Survey. Press **E** to take five rounds. A miss or a shot stopped by the cloak still costs a round. Press **F** for a close strike when an enemy is exposed.

**Esc** opens the [pause menu](screenshots/settings.png). Adjust music and effects separately with the arrows or by clicking the bars. Both start at 80%. **M** mutes the game and **V** toggles [sound captions](screenshots/captions.png). These settings carry over when you restart the case in the same session.

| Find a floor | Investigate the scene |
| --- | --- |
| ![The elevator view of the real stacked rooms.](screenshots/floors.png) | ![The evidence markers in Mara's apartment.](screenshots/crime.png) |
| ![Nell describes finding Mara.](screenshots/ward.png) | ![The film and developing tank in the field bag.](screenshots/bag.png) |

Press **J** to [track a lead](screenshots/file.png) or review an exhibit. Interview [witnesses](screenshots/luz.png), inspect the scene, develop film in the **Tab** bag and compare visitors on the [darkroom](screenshots/darkroom.png) lightbox. Six findings let you name a suspect and file your theory. Four more let you check the alibi, test the mirror and investigate the missing residents.

The encounters in 2B and the [basement](screenshots/laundry.png) are optional. Hold **C** to creep past the dead, keep your distance and watch the noise bar. A sprint or the click of a magazine can wake them. If you retreat, enemy damage and ammo use carry over. Choosing **Confront** ends the search and starts a two-phase fight on the [fourth floor](screenshots/fourth.png). A retry restores your supplies and keeps your evidence. The report reflects your theory and what you found. Progress lasts for the current session.

The preview visits all four stories and the basement. At 0:23 the camera drops into 2A, pans from [Mara’s window](screenshots/inspection.png) across the glass to the tripod, then pulls back. The investigator stays in place throughout the move.

<details>
<summary>Full playthrough and evidence gallery · spoilers</summary>

[Watch the complete case with sound](dist/Negative-Space.mp4) · 3 min 38 s, including both optional encounters and the final report.

[The two visitors](screenshots/photos.png) · [The mirror test](screenshots/mirror.png) · [The transformation](screenshots/vampire.png) · [The blood seal](screenshots/boss.png) · [The silver moth](screenshots/moth.png) · [Closing report](screenshots/report.png)

</details>

## Run from source

From this folder run `mise dev` or `cargo run --locked`. A source build needs Rust and the native build tools. The first build downloads the locked dependencies. The [mise task](mise.toml) also accepts game arguments such as `mise dev --review captures/review`.

The root game uses Bevy 0.20.1. The levels are **3D sets with a 2.5D presentation**. The [building](src/building.rs) has ten [interiors](src/rooms.rs) in a common coordinate system. The [camera](src/shot.rs) moves from orthographic Survey to perspective Witness in 400 ms. [Walls and trim](src/architecture.rs) cut away together. The elevator and directory frame the same stacked meshes and use their projected locations as clickable destinations.

The [stage](src/stage.rs) combines a depth-tested 480 × 270 world with a 1440 × 810 [interface](src/ui.rs). A [second depth pass](src/occlusion.rs) outlines obscured parts of the coat. The mirrors use reversed sets behind apertures with a reflected player and lamp. The changing view is part of the investigation.

The [investigator](src/investigator.rs) uses [eight-direction sprites](screenshots/investigator.png) in Survey. In Witness, her [head](src/investigator/witness/portrait.rs) leads each turn. A [two-bone arm](src/investigator/witness.rs) positions the elbow and wrist in 3D. The [sleeves](src/investigator/witness/sleeve.rs) recede behind the near [shoulder and collar](src/investigator/witness/coat.rs) as she raises her [hands](src/investigator/witness/hand.rs). The same motion carries into the mirror. Nearby lamps catch the edge of the coat and light her back as she turns.

The [case file](src/case.rs), [exhibits](src/evidence.rs), [bag](src/bag.rs), [encounters](src/combat.rs) and [collision checks](src/space.rs) share one [game state](src/game.rs). The [street](src/lot.rs), [cast](src/cast.rs), [residents](src/figures.rs) and [sound mix](src/sound.rs) are generated in Rust.

The [arrival](src/arrival.rs) uses the same [3D sedan](src/sedan.rs) you can walk around on the quay. Its front door, glass, trim and mirror turn together on a hinge. The [driver](src/sedan/driver.rs) reaches for the release, [swings both boots over the sill](src/sedan/driver/pose.rs) and pulls the window frame shut. The camera moves out to the ordinary walking view as the investigator turns toward the lobby.

The [storm](src/weather.rs) runs on the case clock. Rain falls in the 3D street, splashes on paving and runs down individual panes. The reversed set behind the glass uses the same water patterns. [Light from the storm](src/light.rs) reaches the rooms before the thunder. The [basement](src/rooms/laundry.rs) has its own steam and pipe sounds. Encounter warnings are [painted on the floor](src/effects.rs) at the same distances used for the hit checks.

The game and its videos share the same 48 kHz stereo mixer. [Ambient sound](src/sound/ambience.rs) follows the direction of the camera and the distance to the glass, clocks and pipes. [Footsteps](src/sound/fx.rs) change on wet pavement, tile, timber and carpet. An original [score](src/sound/score.rs) in D minor responds to new evidence and both phases of the encounter. Captions for timed warnings pause with their animations.

## Browser build and GitHub Pages

Use Rust via rustup, Python 3 and Git. From the project root, run `mise web-setup` once, then `mise web` and open [the local game](http://127.0.0.1:8000/). Stop the server with Ctrl+C. The [web script](tools/web.py) matches the wasm-bindgen CLI to `Cargo.lock` and installs it under Cargo's target directory if needed.

| Task | Without mise | Result |
| --- | --- | --- |
| `mise web-setup` | `python tools/web.py setup` | Install the WASM target and matching CLI. Repeat after a Rust or wasm-bindgen upgrade. |
| `mise web-build` | `python tools/web.py build` | Build the playable case in `dist/web` using the locked dependencies. |
| `mise web` | After building, run `python -m http.server 8000 --bind 127.0.0.1 --directory dist/web` | Serve the game over HTTP. |
| `mise web-deploy` | Run the build command, then `python tools/web.py deploy` | Rebuild from the current working tree and publish to [GitHub Pages](https://stvnksslr.github.io/the-agency/). |

To publish exactly what you previewed, run `python tools/web.py deploy` on its own. It requires push access to `stvnksslr/the-agency` through `origin`. It stages only the browser files in a temporary repository, skips identical builds and pushes a new commit to `gh-pages`. Your branch and staged changes stay in place. Pages serves the root of `gh-pages`. Pushing to `main` alone does not deploy the game.

## Verify and capture

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --no-deps -- -D warnings
cargo test --locked
cargo check --locked --target wasm32-unknown-unknown
python -m unittest discover -s tools -p test_web.py
```

The [native input tests](src/tests.rs) cover scaled windows, camera reversals, moving and aiming, quiet routes, ammo pickups, reloading, strikes, case leads, an alternate accusation, retreats and retries. The [combat tests](src/combat.rs) include a win against the strongest opponent with no ammunition. The [playthrough controller](src/playthrough.rs) sends movement, key and pointer inputs at 30, 60 and 120 simulated updates per second. The capture modes reuse this route at 30 fps. Use a fresh directory for each film take.

| Command from the project root | Result |
| --- | --- |
| `cargo test --locked -- --include-ignored` | Run all checks, export the stereo mix and draw the poses in `captures/angles` and 780 [camera review frames](src/visual_tests.rs) in `captures/house-angles`. The camera test needs a graphics adapter. |
| `cargo test --locked soundtrack -- --ignored` | Export just the complete mix and cue list to `captures/sound-stage/mix.wav` and `events.txt`. |
| `cargo test --locked camera_contact_sheets -- --ignored` | Capture the eight-second walk in the rain and six-second 2A pan with sound, plus room rotations, close poses, menus and encounter effects. |
| `python tools/movie.py --witness` | Encode both camera moves from the previous test as `dist/Witness.mp4`. |
| `cargo run --locked --release -- --arrival captures/arrival` | Capture just the opening eight seconds at 30 fps with stereo sound. |
| `python tools/movie.py captures/arrival --arrival` | Encode `dist/Arrival.mp4` from the opening capture or the first eight seconds of a full film. |
| `cargo run --locked --release -- --review captures/review` | Capture 48 milestones offscreen, including the ammo pickup and reload. |
| `cargo run --locked --release -- --window-check captures/window` | Run the same route through a hidden, muted native window. |
| `cargo run --locked --release -- --film captures/film` | Capture all frames and the game sound mix. |
| `python tools/movie.py captures/film` | Encode `dist/Negative-Space.mp4` with FFmpeg. |
| `python tools/movie.py captures/film --preview` | Cut the 45-second `dist/Bracken-House.mp4` from the film and the camera test. Run both captures first. |
| `python tools/package.py` | Build, stage and verify the portable Windows ZIP with the x64 MSVC Rust toolchain. |

The `dist`, `captures` and `target` folders hold local build outputs. The [video encoder](tools/movie.py) uses the game’s stereo track and adds short crossfades to the preview at changes of scene.

## Original design bible and camera study

The ferry terminal materials below document the earlier camera prototype. The playable apartment case runs from the project root.

**An illustrated design bible for a supernatural investigation game in Bevy.** In a closed ferry terminal, an investigator finds a tied umbrella. In the glass behind it, the umbrella is open. A player has to be able to see both facts at once.

[Read the interactive edition](design/index.html) · [Open the 24-page PDF](design/The-Agency.pdf) · [Watch the 12-second movement study](design/camera-swap.mp4)

## See the perspective swap

Open `design/index.html` in a browser and choose **Camera study** on page 08. If using the ZIP, extract the folder first. The reader, type, original illustrations and captures work offline. External sources open online.

1. Start in **Survey**. Pick out the stand, the clock and the investigator's bag.
2. Press **Move in**. The camera drops from a high 2.5D composition through the 3D room to **Witness**, just behind her right shoulder. The player stays put.
3. Choose **¼×** or step from frame 12 to 19. Watch the drawing change before the reflection appears. Enable the head and stand markers to check alignment.
4. At frame 24, hide and restore the canopy. Check the two silhouettes in grayscale. File the observation and pull back. Reloading clears the browser note.

The [video](design/camera-swap.mp4) shows the move and its return at full speed in the first six seconds and at quarter speed in the last six. It is silent.

## Find the right material

| Pages | Use |
| --- | --- |
| 02–05 | Play loop, visual reference and timestamped observations from the supplied [Holstin trailer](https://www.youtube.com/watch?v=wtc_9NUQq1I) |
| 06–11 | The first case, both views, 25-step review, camera path, controls and failure rules |
| 12–17 | Character drawings, [palette](design/palettes/agency.gpl), materials, staging, timing, audio and a case form |
| 18–20 | A second case at the municipal baths and a method for designing further claims |
| 21–24 | Bevy projection, asset sizes, review tests and credits |

## Work with the source

- [Run the Bevy 0.20.1 camera study](camera-study/README.md). The Rust source builds the room and pixel drawings. The reader replays its captures.
- [Production notes](design/production.md) specify the rig, asset preparation, case behavior and review sequence. [Measured shot data](design/plates/camera.csv) accompanies the [PNG plates](design/plates/).
- [Concept art and prompts](design/art/README.md) distinguish the four art targets from the rendered study. The reference video stays external.

The original study in `camera-study/` is a fixed, reversible shot with one session-only observation. Persistent case files and the municipal baths remain design proposals.
