"""Build the Bevy game for the browser and publish the staged site to GitHub Pages."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from package import DIST, ROOT, collect_notices, read_cargo_metadata

TARGET = "wasm32-unknown-unknown"
PROFILE = "wasm-release"
SITE = DIST / "web"
REPO = "stvnksslr/the-agency"
BRANCH = "gh-pages"
FILES = (".nojekyll", "index.html", "arrival.png", "IBMPlexMono-Regular.ttf",
         "game.js", "game_bg.wasm", "licenses.txt")


def bindgen(metadata, install=False):
    # The CLI and the Rust crate must use the same wasm-bindgen schema.
    version = next(p["version"] for p in metadata["packages"] if p["name"] == "wasm-bindgen")
    tools = Path(metadata["target_directory"]) / "web-tools"
    local = tools / "bin" / ("wasm-bindgen.exe" if sys.platform == "win32" else "wasm-bindgen")
    for binary in (local, shutil.which("wasm-bindgen")):
        if binary and Path(binary).is_file():
            found = subprocess.check_output([binary, "--version"], text=True).strip()
            if found == f"wasm-bindgen {version}":
                return binary
    if not install:
        raise SystemExit(f"Need wasm-bindgen {version}. Run 'python tools/web.py setup'.")
    subprocess.run(["cargo", "install", "--locked", "wasm-bindgen-cli", "--version",
                    version, "--bin", "wasm-bindgen", "--root", tools], cwd=ROOT, check=True)
    return local


def revision(site):
    # Both requests need a fresh cache key whenever the JS/WASM pair changes.
    digest = hashlib.sha256()
    for name in ("game.js", "game_bg.wasm"):
        digest.update((site / name).read_bytes())
    return digest.hexdigest()[:16]


def build():
    metadata = read_cargo_metadata(TARGET)
    cli = bindgen(metadata)
    # Avoid embedding developer-specific paths in browser diagnostics.
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    flags = [f"--remap-path-prefix={Path.home()}=~", f"--remap-path-prefix={cargo_home}=cargo",
             f"--remap-path-prefix={ROOT}=."]
    subprocess.run(["cargo", "build", "--locked", "--bin", "the-agency",
                    "--config", f"target.{TARGET}.rustflags={json.dumps(flags, ensure_ascii=False)}",
                    "--target", TARGET, "--profile", PROFILE], cwd=ROOT, check=True)
    wasm = Path(metadata["target_directory"]) / TARGET / PROFILE / "the-agency.wasm"
    SITE.mkdir(parents=True, exist_ok=True)
    subprocess.run([cli, wasm, "--target", "web", "--no-typescript", "--out-name", "game",
                    "--out-dir", SITE], cwd=ROOT, check=True)
    template = (ROOT / "web" / "index.html").read_text(encoding="utf-8")
    (SITE / "index.html").write_text(template.replace("{{revision}}", revision(SITE)), encoding="utf-8")
    shutil.copyfile(ROOT / "screenshots" / "arrival.png", SITE / "arrival.png")
    fonts = ROOT / "design" / "type"
    shutil.copyfile(fonts / "IBMPlexMono-Regular.ttf", SITE / "IBMPlexMono-Regular.ttf")
    (SITE / ".nojekyll").write_bytes(b"")
    with TemporaryDirectory() as tmp:
        notices = collect_notices(metadata, Path(tmp), "WebAssembly")
        licenses = [fonts / "OFL-CrimsonText.txt", fonts / "OFL-IBMPlexMono.txt", notices]
        (SITE / "licenses.txt").write_text(
            "\n\n".join(p.read_text(encoding="utf-8") for p in licenses), encoding="utf-8"
        )
    size = (SITE / "game_bg.wasm").stat().st_size
    print(f"Built {SITE} ({size / 1_048_576:.1f} MiB of WebAssembly)")


def git(*args, cwd=ROOT):
    return subprocess.check_output(["git", *args], cwd=cwd, text=True).strip()


def upload(site, remote, object_format):
    # Build an independent commit on top of the last deployment. No checkout,
    # index changes or force push in the source repository.
    ref = f"refs/heads/{BRANCH}"
    with TemporaryDirectory() as tmp:
        git("init", "-q", "-b", BRANCH, f"--object-format={object_format}", cwd=tmp)
        if git("ls-remote", "--heads", remote, ref, cwd=tmp):
            git("fetch", "--quiet", "--depth=1", remote, ref, cwd=tmp)
            git("switch", "--quiet", "--detach", "FETCH_HEAD", cwd=tmp)
        for name in FILES:
            shutil.copyfile(site / name, Path(tmp) / name)
        git("add", "-f", "--", *FILES, cwd=tmp)
        if not git("diff", "--cached", "--name-only", cwd=tmp):
            print("This build is already on gh-pages.")
            return
        git("commit", "-q", "-m", "Publish The Agency web build", cwd=tmp)
        git("push", remote, f"HEAD:{ref}", cwd=tmp)


def deploy():
    remote = git("remote", "get-url", "--push", "origin")
    if remote.removesuffix(".git") not in (f"https://github.com/{REPO}", f"git@github.com:{REPO}"):
        raise SystemExit(f"Expected origin to point to github.com/{REPO}.")
    if (any(not (SITE / name).is_file() for name in FILES)
            or revision(SITE) not in (SITE / "index.html").read_text(encoding="utf-8")):
        raise SystemExit("Incomplete or mismatched build. Run 'python tools/web.py build' first.")
    upload(SITE, remote, git("rev-parse", "--show-object-format"))
    print("GitHub Pages: https://stvnksslr.github.io/the-agency/")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["setup", "build", "deploy"],
                        help="Install tools, build dist/web, or publish the existing build.")
    args = parser.parse_args()
    if args.command == "setup":
        subprocess.run(["rustup", "target", "add", TARGET], cwd=ROOT, check=True)
        print(bindgen(read_cargo_metadata(TARGET), install=True))
    elif args.command == "build":
        build()
    else:
        deploy()


if __name__ == "__main__":
    main()
