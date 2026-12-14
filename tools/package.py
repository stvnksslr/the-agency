"""Build the Windows game, stage its portable files and verify the ZIP."""
from __future__ import annotations

from collections import defaultdict
import json
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
APP = DIST / "The Agency"
LICENSES = APP / "Licenses"
OUT = DIST / "The-Agency-Windows.zip"
TARGET = "x86_64-pc-windows-msvc"


def read_cargo_metadata(target=TARGET):
    result = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", target], cwd=ROOT
    )
    return json.loads(result)


def collect_notices(metadata, output_dir=LICENSES, platform="Windows"):
    # List the locked dependency graph, including build-time tools.
    # Some crates share byte-identical notices. Group those under one heading.
    lines = [
        "The Agency / Negative Space", "",
        f"Rust packages resolved for {platform}, including build dependencies.",
        "The license fields and notices below come from the packaged crates.",
        "Each registry package is available at https://crates.io/crates/NAME/VERSION.",
        "",
    ]
    texts = defaultdict(list)
    for crate in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if not crate.get("source"):
            continue
        name = f'{crate["name"]} {crate["version"]}'
        label = crate["license"] or "see package license file"
        lines.append(f"{name}    {label}")
        folder = Path(crate["manifest_path"]).parent
        for path in sorted(folder.iterdir()):
            if not path.name.lower().startswith(("license", "licence", "copying", "notice")):
                continue
            candidates = [path] if path.is_file() else sorted(path.rglob("*"))
            for f in candidates:
                if f.is_file():
                    notice = f.read_text(encoding="utf-8-sig", errors="replace").strip()
                    if notice:
                        texts[notice].append(f"{name} / {f.relative_to(folder).as_posix()}")
    for notice, labels in texts.items():
        lines.extend(["", "=" * 72, *labels, "", notice])
    file = output_dir / "Rust-dependencies.txt"
    file.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return file


def main():
    host = subprocess.check_output(["rustc", "-vV"], text=True, cwd=ROOT)
    if sys.platform != "win32" or f"host: {TARGET}" not in host:
        raise SystemExit("Build this package with the Windows x64 MSVC host toolchain.")
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    metadata = read_cargo_metadata()
    binary = Path(metadata["target_directory"]) / "release" / "the-agency.exe"
    LICENSES.mkdir(parents=True, exist_ok=True)
    files = [
        shutil.copy2(binary, APP / "The Agency.exe"),
        shutil.copyfile(ROOT / "PLAY.md", APP / "Play Guide.txt"),
        collect_notices(metadata),
    ]
    for font in ("CrimsonText", "IBMPlexMono"):
        name = f"OFL-{font}.txt"
        files.append(shutil.copyfile(ROOT / "design" / "type" / name, LICENSES / name))

    # Only distribute the files explicitly staged above.
    temp = OUT.with_suffix(".zip.tmp")
    with ZipFile(temp, "w", compression=ZIP_DEFLATED, compresslevel=6) as z:
        for file in files:
            z.write(file, file.relative_to(DIST).as_posix())
    with ZipFile(temp) as z:
        if z.testzip() is not None or len(z.namelist()) != len(files):
            raise RuntimeError("Package verification failed")
    temp.replace(OUT)
    print(f"{OUT.name} / {len(files)} files / {OUT.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
