"""Encode the Bevy playthrough, arrival, shoulder view or preview with game audio."""
import argparse
from pathlib import Path
import subprocess
import wave

ROOT = Path(__file__).resolve().parents[1]
ANGLES = ROOT / "captures" / "house-angles"
FPS = 30
RATE = 48000


def preview(source, *, witness=False, survival=False):
    # Half-open frame ranges from the deterministic 30 fps route. The look
    # around 2A begins on the same Survey frame as the uninterrupted case.
    # The new take includes creeping to Kit’s bench and changing magazines.
    # Preserve the edit for the original 6442-frame take as well.
    shift = 99 if survival else 0
    cuts = [
        (0, 477),       # Arrival and lobby
        (910, 1117),    # Elevator, second floor, 2A
        (216, 396),     # Camera test, same room
        (1118, 1158),   # Approach the scene
        (1742, 1835) if survival else (1670, 1763),   # 2B
        (2140 + shift, 2253 + shift),   # Third floor, 3A
        (2746 + shift, 2835 + shift),   # Lightbox
        (3925 + shift, 4019 + shift),   # Basement
        (4320 + shift, 4377 + shift),   # Fourth floor, before the revelation
    ]
    camera = {2: "inspection"}
    if witness:
        cuts = [(480, 720), (216, 396)]
        camera = {0: "witness", 1: "inspection"}
    inputs, graph, pictures = [], [], []
    # Add 100 ms of sound *before* each new shot. Crossfading the preceding
    # tail into this handle keeps every action on its original video frame.
    # The inspection begins at 1117 with a sample-exact preroll of the same
    # game. It joins the previous shot directly, without an extra fade.
    overlap = 3
    samples = RATE // FPS
    for n, (first, end) in enumerate(cuts):
        sweep = camera.get(n)
        source_frames = ANGLES / "angle-%03d.png" if sweep else source / "%05d.png"
        sound = ANGLES / f"{sweep}.wav" if sweep else source / "sound.wav"
        handle = overlap if n and not sweep else 0
        start = 0 if sweep else first - handle
        count = end - first
        if sweep:
            if not sound.is_file() or not all(
                (ANGLES / f"angle-{i:03}.png").is_file() for i in range(first, end)
            ):
                raise SystemExit("Run the camera_contact_sheets test to capture both camera moves.")
            with wave.open(str(sound), "rb") as wav:
                if wav.getframerate() != RATE or wav.getnframes() != count * samples:
                    raise SystemExit(f"Capture length mismatch for {sweep}.")
        inputs.extend([
            "-framerate", str(FPS), "-start_number", str(first),
            "-t", str(count / FPS), "-i", str(source_frames),
            "-ss", str(start / FPS), "-i", str(sound),
        ])
        pictures.append(f"[{2*n}:v]")
        # The standalone camera moves are from different rooms. Soften the
        # audio cut at the doorway without losing a frame from either take.
        fades = ""
        if witness:
            fades = ",afade=in:d=0.08"
            if n == 0:
                fades += f",afade=out:st={count / FPS - .1}:d=0.1"
        graph.append(
            f"[{2*n+1}:a]aresample={RATE},aformat=channel_layouts=stereo,"
            f"atrim=end_sample={(count + handle) * samples},asetpts=PTS-STARTPTS{fades}[a{n}]"
        )
        if not n:
            continue
        join = (f"acrossfade=ns={handle * samples}:c1=tri:c2=tri" if handle
                else "concat=n=2:v=0:a=1")
        previous = "a0" if n == 1 else f"mix{n-1}"
        graph.append(f"[{previous}][a{n}]{join}[mix{n}]")
    length = sum(end - first for first, end in cuts) / FPS
    graph.extend([
        "".join(pictures) + f"concat=n={len(cuts)}:v=1:a=0[picture]",
        f"[picture]fade=out:st={length-.55}:d=0.55,scale=out_color_matrix=bt709,format=yuv420p[v]",
        # Concat uses microseconds. Rebuild timestamps from sample counts
        # so rounding across successive fades can't shorten the AAC track.
        f"[mix{len(cuts)-1}]afade=out:st={length-.55}:d=0.55,"
        f"asettb=expr=1/{RATE},asetpts=N[a]",
    ])

    return [*inputs, "-filter_complex", ";".join(graph), "-map", "[v]", "-map", "[a]"], length


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, nargs="?", default=ROOT / "captures" / "film")
    edit = parser.add_mutually_exclusive_group()
    edit.add_argument("--preview", action="store_true", help="Include the GPU camera test in a 45 second edit")
    edit.add_argument("--arrival", action="store_true", help="Export the opening from an arrival capture or the full film")
    edit.add_argument("--witness", action="store_true", help="Export both shoulder moves from the GPU camera test")
    args = parser.parse_args()
    sound = args.source / "sound.wav"
    if not args.witness:
        with wave.open(str(sound), "rb") as wav:
            length = wav.getnframes() / wav.getframerate()
        frames = sorted(args.source.glob("?????.png"))
        if [p.stem for p in frames] != [f"{i:05}" for i in range(round(length * FPS))]:
            raise SystemExit("The film is incomplete or the audio and picture lengths do not match.")

    if args.witness:
        inputs, length = preview(args.source, witness=True)
        name = "Witness"
        title = "Witness | Over the shoulder"
    elif args.preview:
        if len(frames) not in (6442, 6541):
            raise SystemExit("Check the preview edit points against the new playthrough.")
        inputs, length = preview(args.source, survival=len(frames) == 6541)
        name = "Bracken-House"
        title = "Bracken House | Gameplay preview"
    else:
        if args.arrival:
            if length < 8:
                raise SystemExit("An arrival capture needs at least eight seconds.")
            length = 8
        inputs = [
            "-framerate", str(FPS), "-t", str(length), "-i", str(args.source / "%05d.png"),
            "-t", str(length), "-i", str(sound),
            "-vf", "scale=out_color_matrix=bt709,format=yuv420p",
            "-af", f"aresample={RATE},afade=t=out:st={length-.42:.3f}:d=0.42",
        ]
        name = "Arrival" if args.arrival else "Negative-Space"
        title = "Negative Space | Arrival" if args.arrival else "Negative Space | Bevy demo"

    destination = ROOT / "dist" / f"{name}.mp4"
    destination.parent.mkdir(exist_ok=True)
    temporary = destination.with_suffix(".tmp.mp4")
    subprocess.run([
        "ffmpeg", "-loglevel", "error", "-y", *inputs,
        "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
        "-c:v", "libx264", "-crf", "14", "-preset", "medium",
        "-c:a", "aac", "-b:a", "224k", "-movflags", "+faststart",
        "-metadata", f"title=The Agency | {title}", str(temporary),
    ], check=True)
    temporary.replace(destination)
    print(f"{round(length * FPS)} frames, {length:.2f} seconds, {destination.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
