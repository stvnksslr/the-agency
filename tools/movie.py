"""Encode the 30 fps Bevy playthrough or a short preview with the game mix."""
import argparse
from pathlib import Path
import subprocess
import wave

ROOT = Path(__file__).resolve().parents[1]
ANGLES = ROOT / "captures" / "house-angles"
FPS = 30
RATE = 48000


def preview(source):
    # Half-open frame ranges from the deterministic 30 fps route. The look
    # around 2A begins on the same Survey frame as the uninterrupted case.
    cuts = [
        (0, 408),       # Arrival and lobby
        (813, 1042),    # Elevator, second floor, 2A
        (216, 396),     # Camera test, same room
        (1043, 1095),   # Approach the scene
        (1588, 1696),   # 2B
        (2055, 2178),   # Third floor, 3A
        (2666, 2765),   # Lightbox
        (3850, 3944),   # Basement
        (4245, 4302),   # Fourth floor, before the revelation
    ]
    inputs, graph, pictures = [], [], []
    # Add 100 ms of sound *before* each new shot. Crossfading the preceding
    # tail into this handle keeps every action on its original video frame.
    # The inspection begins at 1042 with a sample-exact preroll of the same
    # game. It joins the previous shot directly, without an extra fade.
    overlap = 3
    samples = RATE // FPS
    for n, (first, end) in enumerate(cuts):
        sweep = n == 2
        source_frames = ANGLES / "angle-%03d.png" if sweep else source / "%05d.png"
        sound = ANGLES / "inspection.wav" if sweep else source / "sound.wav"
        handle = overlap if n and not sweep else 0
        start = 0 if sweep else first - handle
        count = end - first
        inputs.extend([
            "-framerate", str(FPS), "-start_number", str(first),
            "-t", str(count / FPS), "-i", str(source_frames),
            "-ss", str(start / FPS), "-i", str(sound),
        ])
        pictures.append(f"[{2*n}:v]")
        graph.append(
            f"[{2*n+1}:a]aresample={RATE},aformat=channel_layouts=stereo,"
            f"atrim=end_sample={(count + handle) * samples},asetpts=PTS-STARTPTS[a{n}]"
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
    parser.add_argument("--preview", action="store_true", help="Include the GPU camera test in a 45 second edit")
    args = parser.parse_args()
    sound = args.source / "sound.wav"
    with wave.open(str(sound), "rb") as wav:
        length = wav.getnframes() / wav.getframerate()
    frames = sorted(args.source.glob("?????.png"))
    if [p.stem for p in frames] != [f"{i:05}" for i in range(round(length * FPS))]:
        raise SystemExit("The film is incomplete or the audio and picture lengths do not match.")

    if args.preview:
        if len(frames) != 6216:
            raise SystemExit("Check the preview edit points against the new playthrough.")
        with wave.open(str(ANGLES / "inspection.wav"), "rb") as wav:
            if wav.getnframes() != wav.getframerate() * 6:
                raise SystemExit("Run the camera contact sheet test to refresh the 2A inspection.")
        inputs, length = preview(args.source)
        name = "Bracken-House"
        title = "Bracken House | Gameplay preview"
    else:
        inputs = [
            "-framerate", str(FPS), "-i", str(args.source / "%05d.png"), "-i", str(sound),
            "-vf", "scale=out_color_matrix=bt709,format=yuv420p",
            "-af", f"aresample={RATE},afade=t=out:st={length-.42:.3f}:d=0.42",
        ]
        name = "Negative-Space"
        title = "Negative Space | Bevy demo"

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
