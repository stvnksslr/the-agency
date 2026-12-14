# Lost Property · Bevy camera study

[Design bible](../design/index.html#study) · [12-second preview](../design/camera-swap.mp4) · [Technical notes](../design/production.md)

This is one playable camera move. A stationary investigator and a tied umbrella occupy a 3D ferry hall. **Survey** uses a high orthographic view. **Approach** is the changing geometry and lens between the two poses. **Witness** is a perspective view over the investigator's right shoulder. The diagnostic midpoint lets an artist pause inside the move.

## Run

Use a Rust toolchain with Cargo, the normal native build tools for your platform and a graphics adapter that Bevy can use. The checked-in lockfile pins Bevy 0.20.1. The first build needs dependency downloads unless already cached. From this folder run

```sh
cargo run --locked
```

The study starts at 1440 × 810. Resize to compare the pixel scale. The title bar shows the current frame, transition preference, glass and observation status. All drawings are created in Rust at startup. Neither an asset download nor a running web server is needed at runtime.

| Input | Effect |
| --- | --- |
| Space | Move in, return or reverse partway. From a paused partial frame, continue in. |
| Right mouse | Hold for the shoulder, release to return. |
| 1 / 2 / 3 | Pause at Survey, midpoint or Witness. |
| Left / Right | Step one of 24 intervals in either direction. |
| T | Toggle instant cuts for the automatic move. The title reads Cut or Move. |
| V | Hide or restore the canopy in the glass. The folded item stays put. |
| Enter | File the observation in Witness with the canopy enabled. The title reads Filed. |
| R | Reset to Survey, clear the note and restore the initial preferences. |
| Esc | Quit. |

A filed observation survives a return to Survey. It clears on reset or exit. The study has no roaming, sound, save file, case form or second room. The aperture in the back wall opens onto a second set used for the reflection. Its sightlines are authored for this path.

## Inspect the implementation

| Source | Responsibility |
| --- | --- |
| [lens.rs](src/lens.rs) | Orbit, tilt, focus plane, reverse depth, projection and reveal curves |
| [main.rs](src/main.rs) | Input, presentation, frame capture, timing, CSV output and control tests |
| [agent.rs](src/agent.rs) | Two registered pixel drawings and a camera-facing cutout |
| [case.rs](src/case.rs) | Brass clock, folded umbrella and canopy |
| [hall.rs](src/hall.rs) | 3D hall, opening, reflected set, counter, bench and rail |
| [surfaces.rs](src/surfaces.rs) | Floor, tiles, window light, shadows and glass |
| [ink.rs](src/ink.rs) | Integer drawing operations, sRGB plates and ordered thresholds |

## Test and capture

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets --no-deps -- -D warnings
cargo run --locked -- --help
cargo run --locked -- --sample captures/keys
cargo run --locked -- --export captures/full
```

The last two commands render offscreen with Bevy and a graphics adapter. They write into the specified directory and replace matching file names. The short capture includes frames 00, 06, 12, 15, 17, 19, 21 and 24. The full capture includes all 25 views. Both write the empty-glass control, five source plates and the complete camera table. A cold graphics pipeline may take time on its first run.

To deliberately refresh the book after approving a changed shot, see [the rebuild sequence](../design/production.md#rebuild-the-edition). The HTML and video use rendered views. Changing the Rust source alone leaves those views unchanged.
