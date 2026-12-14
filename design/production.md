# The Agency · Art and camera production notes

[Illustrated bible](index.html) · [Shot review](index.html#study) · [Bevy controls](../camera-study/README.md) · [Camera data](plates/camera.csv)

Use the first room to decide whether a player can identify a contradiction when the camera changes scale. The folded umbrella stays in the room. The open one appears in the glass. The camera lets the player see both readings at once.

## What the study establishes

The **2.5D** look comes from a high parallel projection, a drawn figure, painted light and objects with real depth. The **3D approach** changes the overlap of the counter, frame and reflected windows. The **over-the-shoulder view** uses a perspective projection and a separately drawn near figure. The same floor, clock, stand, investigator and camera target persist throughout.

The artist can pause at the midpoint. In ordinary play it is part of a reversible 400 ms move. The camera has two resting views. The study tests one subject, a static pose and one path. Navigation, a free look cone, dynamic light, report logic, audio, persistent outcomes and the municipal baths are proposed extensions.

The supplied [Holstin trailer](https://www.youtube.com/watch?v=wtc_9NUQq1I) informed the observation that a landmark can remain readable as a small figure gives way to a shoulder. See [18 seconds](https://www.youtube.com/watch?v=wtc_9NUQq1I&t=18s) and [53 seconds](https://www.youtube.com/watch?v=wtc_9NUQq1I&t=53s). Pages 04–05 identify what is visible and what we draw from it. The shots, art, resolution, timings and math here belong to this project. The game uses its own public buildings, visual motifs, cases, forms and investigator.

## Build the room around a comparison

1. Write two statements a player can verify without a line of dialogue. For the terminal they are “The strap is fastened” and “The canopy in the mirror is open.”
2. Choose the thing that stays still. Give it an unmistakable contour, a place on the floor and a visible relationship to a landmark. Here the crook faces right, the brass stand sits in water and a clock stays above the counter.
3. Stage the high view first. Let the counter explain why someone would enter. Leave an empty aisle wide enough to read. Spend a few of the brightest steps on the dial and the clasp. Reserve the strongest red for the comparison.
4. Block the last frame in the same room. Leave space between the investigator and the stand. Keep the two hooks apart and the full arc inside the frame. Check the opening from the intermediate camera positions before detailing any wall.
5. Move forward and backward with the anomaly disabled. If a new corner opens into emptiness, cap the set. If a pillar blocks the stand, change the path or the player position. Approve this pass before painting the anomaly.
6. Introduce one discrepancy. For the terminal the near drawing finishes first, then the canopy resolves. For the baths the ring remains grounded until the camera settles, then physically rises. A player must be able to tell which kind of change they saw.

## Shot 01 · Lost Property

All distances below are in meters. Bevy uses +Y up. The front wall lies at z = 0. The investigator faces toward decreasing z. Logical screen coordinates start at the upper left of a 480 × 270 image. The reference poses and timings are measured from [the rig](../camera-study/src/lens.rs).

| Point | x | y | z | Purpose |
| --- | ---: | ---: | ---: | --- |
| Fold | 0.350 | 0.910 | 0.920 | View target and inspection anchor |
| Sole | −0.235 | 0 | 4.020 | Floor contact |
| Head | −0.235 | 1.590 | 4.020 | Common registration point for both drawings |
| Clock | −2.052 | 2.349 | 0.208 | Persistent landmark just left of the glass |
| Reflected canopy center | 1.090 | 1.850 | −0.920 | Separate cutout behind the opening |

| Frame | Time | Yaw | Down tilt | Distance | Span at fold¹ | Perspective mix | Fold x, y |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| [00](plates/view-00.png) | 0 ms | 26.00° | 34.00° | 13.000 | 6.700 | 0% | 310, 131 |
| [12](plates/view-12.png) | 200 ms | 6.93° | 15.36° | 5.565 | 4.479 | 69.22% | 296, 147 |
| [15](plates/view-15.png) | 250 ms | 1.75° | 12.45° | 4.443 | 3.863 | 85.86% | 291, 153 |
| [17](plates/view-17.png) | 283 ms | −0.75° | 11.52° | 4.089 | 3.533 | 93.21% | 288, 156 |
| [19](plates/view-19.png) | 317 ms | −2.39° | 11.12° | 3.943 | 3.277 | 97.58% | 286, 159 |
| [24](plates/view-24.png) | 400 ms | −3.50° | 11.00° | 3.900 | 2.994 | 100% | 283, 163 |

¹ Full vertical span. The code stores its half as `Lens.span`. The last value corresponds to a nominal vertical field of view of roughly 42°. The lens is shifted to compose the subject off center.

### Lens and position

Let `t` run linearly from 0 to 1 over 400 ms. Releasing Inspect runs the same parameter backward. The export samples `t = frame / 24` including both endpoints. The runtime advances by elapsed seconds.

```text
q = t² × (3 − 2t)
r = 1 − q
yaw     = −3.5° + 29.5° × r^1.5
pitch   =   11° +   23° × r^2.4
D       = 3.90 + 9.10 × r^2.45
S       = 3.35 × (1.497 / 3.35)^q
k       = 1 − r^1.7
anchor  = (0.646 − 0.057q, 0.485 + 0.117q)
eye     = fold + D × (sin(yaw)cos(pitch), sin(pitch), cos(yaw)cos(pitch))
```

Aim from `eye` toward the fold. Use zero roll. For a view-space point at positive depth `d = −z`, the divisor is `w = (1 − k) + k × d / D`. At the fold, `w` stays 1. At the start, parallel edges remain parallel. At the end, doubling depth halves projected size. Tilt, position, span and framing change along with the projection. A crop of the high image could never reveal the window parallax.

Map the normalized anchor to clip space with `(2x − 1, 1 − 2y)`. Multiply this offset by `w` in homogeneous coordinates. At aspect ratio `a`, the unshifted normalized coordinates are `(x / (S × a × w), y / (S × w))`. Use a finite 0.04–34 m range. Reverse depth maps near to 1 and far to 0. The corner calculation uses the same offset and divisor as the render matrix. See [Bevy’s custom projection example](https://bevy.org/examples/camera/custom-projection/) for the API pattern.

### One frame in Bevy

1. Consume input or select a deterministic sample. Decide the target and update `Study.phase`. Only a settled Witness pose with visible glass permits a new note.
2. Evaluate one `Rig`. Project the head and sole using it. Choose the drawing for each pixel and update the canopy mask. Set the world camera transform and custom projection together before camera propagation.
3. Render the depth-tested world with `Camera3d` at order −1 into a nearest-sampled sRGB image. Use opaque geometry and masked cutouts. The proof uses unlit materials, painted light, no MSAA, no tonemapping and no deband dithering.
4. For a window, draw the image once with `Camera2d` on a separate render layer. Fit the largest whole-number scale and center the result. Below native size the image fits down. At 1366 × 768 the scene is 960 × 540. At 1920 × 1080 it fills the screen. Use a separate display-resolution layer for text in the game. See [Bevy’s pixel grid example](https://bevy.org/examples/2d-rendering/pixel-grid-snap/).
5. For a capture, read the world target directly. Exclude presentation, title and any debug indicators. Never derive animation timing from the speed of GPU readback.

## Drawing and material specifications

Use the [24 sRGB swatches](palettes/agency.gpl) as anchors. Variations in the light and painted wear can add intermediate colors. Check the contour on a single native frame before trusting the enlarged presentation.

| Asset | Source | Registration or material rule |
| --- | --- | --- |
| [Survey drawing](plates/agent.png) | 40 × 72 | Head at (21, 9). Floor at row 70. The bag hangs at the left hip. |
| [Shoulder drawing](plates/shoulder.png) | 222 × 487 | Head at (102, 72). Keep bun, brass barrette, collar and strap. The lower canvas permits the transition crop. |
| [Physical stand](plates/closed.png) | 42 × 150 | Plane 0.465 × 1.45 m. Keep a gap inside the crook and a light step on the tie. |
| [Canopy](plates/open.png) | 148 × 132 | Plane 2.03 × 1.81 m. Keep the lower hook visibly separate from the real handle. |
| [Clock](plates/clock.png) | 76 × 76 | Plane 0.63 m square. The hands read 10:50 throughout the study. |
| Floor | 672 × 504 | 12 × 9 m. A half-meter slab spans 28 texels. Contact and window light are painted into the surface. |
| Wall | 768 × 256 | 12 × 4 m. Use a continuous seam at 64 texels per meter. Use real thickness at silhouette edges. |

### Joining the two drawings

Project the sole and the head first. Scale the 61-pixel gap in the full drawing to those projected points. The near drawing has its own scale and density. Snap the shared head point once at the final logical raster. In the study a 256 × 400 masked plane holds the visible portion of both drawings. It faces the camera at head depth. This approximation works while the path is clear. For a moving actor, check the plane against doorframes and split foreground props or limbs into their own depth layers where contact requires it.

Use the [4 × 4 Bayer pattern](../camera-study/src/ink.rs) to select one source at each sample. A transparent sample exposes the room. Selecting the other drawing underneath it would create a second edge. For threshold value `b`, select the new drawing when `(b + 0.5) / 16 < coverage`.

| Interval | Effect | What to look for |
| --- | --- | --- |
| 0–220 ms | Full figure and changing lens | Feet stay attached. The camera sees the stand throughout. |
| 220–288 ms | Transfer from full to close drawing | Screen-space ordered mask. Check frames 14–17 for a second cheek, a missing strap or a clipped shoulder. |
| 288–292 ms | Both changes at rest | No overlap in the two coverage curves. This interval may fall between display frames. |
| 292–360 ms | Open canopy appears | The threshold pattern is in canopy texture space. The room and physical item stay fixed. |
| 360–400 ms | Finish camera travel | Preserve the edge of the glass. A note becomes possible at 400 ms. |

For each change use smoothstep across its interval. The [CSV](plates/camera.csv) records coverage before thresholding. It also records continuous pixel positions before rounding. Frames 00–24 are 25 samples separated by 24 intervals. The instant mode goes straight to the requested endpoint. The evidence and filing condition are identical.

### Drawings for the walkable version

Start with a rear idle, a rear three-quarter idle and two adjacent walk directions. Verify how the feet meet turns and test a diagonal approach before commissioning all directions. Give the bag and scarf a consistent side. Do a separate opposite-side pass for asymmetric gear. Keep the viewing direction and world-facing data separate so a change in camera never changes which foot bears the weight.

A useful first animation test is an eight-drawing walk at 10–12 drawings per second. Mark both foot plants. Set the stride from movement distance and match the ground displacement between plants. Sample body art on these holds while the camera continues every display frame. During inspection, finish the planted pose before changing drawings. Defer optional breathing, cloth motion and glints until both pieces of evidence can be read without motion.

The hall uses painted amber and cool window bands. In a walkable slice, move the foot shadow off the static floor and under the actor. Keep large lighting changes in a small number of discrete value steps. Use the fourth step sparingly for brass or wet edges. Test a dark coat against the wall in monochrome. Add a narrow lit plane to the collar before reaching for an outline around the whole figure.

### Reflected space

The wall has a real opening with a brass frame. A dim duplicate floor and windows sit behind it and provide parallax. The canopy is offset from a physical reflection to keep the hooks separate. This is a staged reflection for a limited path. No mirror pass is rendered. A freely orbiting camera could expose the shallow set or reveal a missing actor reflection.

For production, keep the wall solid for collision and keep the duplicate scenery out of interaction queries. Give the real stand the only examination ID. Test a camera volume along the view path separately from the agent's line of sight. A decorative panel may be hidden if explicitly tagged. A bearing wall or locked door must still block inspection. If a shorter shot cannot clear the obstruction, leave the camera in Survey and indicate a nearby valid position.

## Proposed game logic

| Event | Camera | Case state |
| --- | --- | --- |
| Select an ordinary or anomalous object | Lock the visible subject and save the current high pose. | No note. Use the same inspect cue for both. |
| Hold Inspect or use the toggle | Advance the approved path. Keep the selected ID even if another object crosses center. | No automatic finding. |
| Release during travel | Reverse from the current fraction. Restore the saved framing at zero. | No new observation. Never spend a clue on a canceled move. |
| Confirm in Witness | Keep the shoulder stable while the player reads. | File the literal pair with subject ID and world state. Leave the cause open. |
| Return to Survey | Restore direction and movement. | Keep the note. Hide optical effects outside the angle. Retain physical changes. |
| Reopen a case | Restore the last valid view or return to the safe high pose. | Restore the world facts before evaluating visibility. |

For **Lost Property**, use one subject with facts `fastening = closed` and `glass = open_canopy`. A dry aisle is supporting context. If the player submits the aisle alone, the clerk asks what the fastening looked like. Returning the property produces a signed collection slip. Retaining it leaves it on the shelf.

For **The Dry Bath**, the grounded ring remains in place for 0.5 s after arrival, rises for 1.2 s and stops at the mineral stain. Keep the shadow on dry tile. Save the physical height independently of camera phase. Choose an explicit policy for interruption. A useful starting rule is that the lift continues once it starts, and a canceled look before the lift leaves the ring grounded. Make the outcome visible on return.

For an **ordinary lift lobby**, let a polished panel duplicate a call light. Show both lamps blinking together and aligning as the player steps aside. The same camera and reporting process should allow an ordinary explanation.

## Review before approval

1. Run the tests in the [native study](../camera-study/README.md). They check continuous projection, reverse depth, frustum corners, separation, ordered thresholds, timing, control and filing. The 30, 60 and 120 fps tests use simulated frame deltas. They do not measure GPU throughput.
2. Compare [frame 24](plates/view-24.png) with the [control](plates/control.png). On the supplied render, 5,020 of 129,600 RGB pixels differ. The inclusive changed bounds are x 259–383 and y 23–122. The investigator, stand, frame, clock and floor match. Other adapters can vary at texture and depth boundaries. Treat the location of the difference as the important check.
3. Step forward and back at 1× native resolution and 4× enlargement. Review the edge of every post and the gap above the bun. If a painted mark crawls at a grazing angle, group it into a larger shape or move it off the receding plane.
4. Try a hold, toggle, instant cut, mid-move cancel and hidden-canopy control. Check both in grayscale and in silence. Add captions outside the evidence area and a literal description of both facts to the final game. A note should require a deliberate action in every mode.
5. Give the first playable room to five new players. Ask what changed, which object stayed still and what they would put in the report. Aim for four independent correct comparisons. This is a proposed playtest, with no results claimed.
6. Profile the changed-view path on the intended hardware before increasing resolution. The proof updates the actor and canopy on the CPU when its view key changes. First profile CPU plate construction and texture uploads. If either dominates, keep the two source atlases resident and evaluate the masks in a material. Recheck the same landmark and control images after the change.

## Rebuild the edition

The supplied book and preview work as delivered. To replace them intentionally after changing the rig, run these commands from the project root. They overwrite the corresponding generated files.

```sh
cargo run --locked --manifest-path camera-study/Cargo.toml -- --export design/plates
node design/make-clip.mjs
uv run design/print.py
```

The first command uses a graphics adapter with no window. The second uses Node and an FFmpeg build with libx264. It enlarges native frames by 4× using nearest sampling and encodes a 720-frame, 60 fps H.264 review copy. Judge exact colors and edges from the lossless PNGs. The third uses Python, Playwright, PyMuPDF and a local Chrome, Edge or Playwright Chromium. It rebuilds `plates/poses.js` from the CSV and prints the PDF with named links and one bookmark per page. With those packages already installed, `python design/print.py` also works.

The shot diagrams, captions and measured values in this edition describe the supplied rig. After changing it, revise those static values in [the HTML](index.html) and this document. The interactive readouts update from the CSV. The four [concept plates](art/README.md) are standalone composition targets and are never used to generate the camera frames.
