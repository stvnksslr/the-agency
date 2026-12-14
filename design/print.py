# /// script
# requires-python = ">=3.10"
# dependencies = ["playwright>=1.50,<2", "pymupdf>=1.25,<3"]
# ///
"""Build the offline camera data and the bookmarked, linked PDF from the reader.

Run from any directory with uv run path/to/print.py. An installed Chrome, Edge
or Playwright Chromium is required. No local server or external page is used.
"""
import csv
import json
import math
from pathlib import Path

import pymupdf
from playwright.sync_api import Error, sync_playwright

ROOT = Path(__file__).resolve().parent
TARGET = ROOT / "The-Agency.pdf"


def pose_data():
    """Use a script rather than fetch() so that the book can open from disk."""
    with (ROOT / "plates/camera.csv").open(encoding="utf-8", newline="") as data:
        rows = [
            {k: int(v) if k == "frame" else float(v) for k, v in row.items()}
            for row in csv.DictReader(data)
        ]
    assert [r["frame"] for r in rows] == list(range(25)), "Export all captures first"
    for r in rows:
        assert all(map(math.isfinite, r.values()))
        assert (ROOT / f"plates/view-{r['frame']:02}.png").is_file()
    assert (ROOT / "plates/control.png").is_file()
    data = "window.agencyPoses = " + json.dumps(rows, separators=(",", ":")) + ";\n"
    (ROOT / "plates/poses.js").write_text(data, encoding="utf-8", newline="\n")


def launch(engine):
    for channel in ("chrome", "msedge", None):
        try:
            return engine.chromium.launch(channel=channel, headless=True)
        except Error:
            pass
    raise SystemExit("Install Chrome, Edge or Playwright Chromium to print this book.")


def typeset(page):
    page.goto((ROOT / "index.html").as_uri(), wait_until="load")
    page.emulate_media(media="print")
    page.evaluate("document.fonts.ready")
    # Keep named destinations and external sources. Never export the author's
    # absolute disk paths into PDF annotations. Paths are printed on page 24.
    # Make the small integer design diagrams a single grid each so that PDF
    # antialiasing cannot introduce seams between adjacent rectangles.
    page.evaluate("""async () => {
        for (const a of document.querySelectorAll('a[href]')) {
            const link = a.getAttribute('href');
            if (!link.startsWith('#') && !link.startsWith('https://')) {
                a.removeAttribute('href');
            }
        }
        for (const grid of document.querySelectorAll('.chipboard svg,.stipple svg')) {
            const c = document.createElement('canvas');
            c.width = grid.viewBox.baseVal.width;
            c.height = grid.viewBox.baseVal.height;
            const brush = c.getContext('2d');
            for (const r of grid.querySelectorAll('rect')) {
                brush.fillStyle = r.getAttribute('fill');
                brush.fillRect(...['x','y','width','height'].map(k => +r.getAttribute(k)));
            }
            const img = new Image();
            img.className = 'px';
            img.style.width = getComputedStyle(grid).width;
            img.style.marginBottom = getComputedStyle(grid).marginBottom;
            img.alt = grid.getAttribute('aria-label') || '';
            img.src = c.toDataURL();
            grid.replaceWith(img);
        }
        await Promise.all([...document.images].map(i=>i.decode()));
    }""")
    pages = page.evaluate("""() => Array.from(document.querySelectorAll('article'), e=>{
        const foot = e.querySelector('.foot');
        const box = e.getBoundingClientRect();
        return {title: e.dataset.label, id:e.id,
            excess:e.scrollHeight-e.offsetHeight,
            margin:foot ? box.bottom-foot.getBoundingClientRect().bottom : 23,
            overlap:foot && foot.getBoundingClientRect().top <
                e.querySelector('.body').getBoundingClientRect().bottom - .1 };
    })""")
    for item in pages:
        if item["excess"] > 1 or item["margin"] < 20 or item["overlap"]:
            raise ValueError(f"Page does not fit the print sheet: {item}")
    rendered = page.pdf(prefer_css_page_size=True, print_background=True, tagged=True)
    return pages, rendered


def finish(pages, rendered):
    with pymupdf.open(stream=rendered, filetype="pdf") as pdf:
        assert len(pdf) == len(pages) == 24
        pdf.set_metadata({
            "title": "The Agency | Visual design bible",
            "subject": "Supernatural investigation, pixel art and camera direction in Bevy",
            "keywords": "The Agency, 2.5D, 3D, pixel art, over the shoulder, Bevy",
            "creator": "The Agency | Field edition 01",
        })
        starts = {1, 2, 3, 4, 6, 8, 12, 17, 18, 21, 24}
        pdf.set_toc([
            [1 if i in starts else 2, f"{i:02}   {p['title'].rstrip('.')}", i, 0]
            for i, p in enumerate(pages, 1)
        ])
        binary = pdf.tobytes(garbage=4, deflate=True)
    with pymupdf.open(stream=binary, filetype="pdf") as pdf:
        assert len(pdf.get_toc()) == len(pages)
        links = [l for p in pdf for l in p.get_links()]
        assert all("file" not in l for l in links)
        ids = {p["id"]: i for i, p in enumerate(pages)}
        for link in links:
            if "nameddest" in link:
                assert link["page"] == ids[link["nameddest"]]
            if "uri" in link:
                assert link["uri"].startswith("https://")
        assert pdf.resolve_link("#study")[0] == ids["study"]
        assert all(len(p.get_text().strip()) > 100 for p in pdf)
        assert b"file:///" not in binary
    TARGET.write_bytes(binary)
    print(f"{TARGET.name} | {len(pages)} pages | {len(links)} links | {len(binary):,} bytes")


if __name__ == "__main__":
    pose_data()
    with sync_playwright() as engine:
        browser = launch(engine)
        try:
            sheet = browser.new_page(viewport={"width": 1248, "height": 824})
            sheet.route("https://**", lambda route: route.abort())
            finish(*typeset(sheet))
        finally:
            browser.close()
