"""Build the Windows game, stage its portable files and verify the ZIP."""
from __future__ import annotations

from collections import defaultdict
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
APP = DIST / "The Agency"
LICENSES = APP / "Licenses"
OUT = DIST / "The-Agency-Windows.zip"
UPDATER = "Update The Agency.exe"
REPO = "stvnksslr/the-agency"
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


def build_updater(output, version, files):
    # The Windows .NET Framework compiler produces a standalone desktop utility.
    # Compile the actual package list into it so extraction only uses known paths.
    compiler = Path(os.environ["SystemRoot"]) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    source = ROOT / "tools" / "updater"
    names = ", ".join(json.dumps(name) for name in files)
    with TemporaryDirectory() as tmp:
        build = Path(tmp) / "Build.cs"
        build.write_text(f"""
[assembly: System.Reflection.AssemblyInformationalVersion({json.dumps(version)})]
internal static class Build {{
    internal const string Repository = {json.dumps(REPO)};
    internal const string Archive = {json.dumps(OUT.name)};
    internal const string Folder = {json.dumps(APP.name)};
    internal const string Updater = {json.dumps(UPDATER)};
    internal static readonly string[] Files = {{ {names} }};
}}
""", encoding="utf-8")
        subprocess.run([
            compiler, "/nologo", "/target:winexe", "/platform:x64", "/optimize+",
            "/warnaserror+", "/reference:System.IO.Compression.dll,System.Net.Http.dll",
            f"/resource:{ROOT / 'screenshots' / 'arrival.png'},arrival.png",
            f"/out:{output}", build, source / "Update.cs", source / "Window.cs",
        ], check=True, cwd=ROOT)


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

    version = next(p["version"] for p in metadata["packages"]
                   if p["id"] == metadata["resolve"]["root"])
    files.append(APP / UPDATER)
    build_updater(files[-1], version, [f.relative_to(APP).as_posix() for f in files])

    # Only distribute the files explicitly staged above.
    temp = OUT.with_suffix(".zip.tmp")
    with ZipFile(temp, "w", compression=ZIP_DEFLATED, compresslevel=6) as z:
        for file in files:
            z.write(file, file.relative_to(DIST).as_posix())
    with ZipFile(temp) as z:
        if z.testzip() is not None or len(z.namelist()) != len(files):
            raise RuntimeError("Package verification failed")
    temp.replace(OUT)
    print(f"{OUT.name} / v{version} / {len(files)} files / {OUT.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
