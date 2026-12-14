"""Exercise the Pages uploader against a disposable local Git server."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import web


class PagesTest(unittest.TestCase):
    @patch.dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull,
                GIT_AUTHOR_NAME="Test", GIT_COMMITTER_NAME="Test",
                GIT_AUTHOR_EMAIL="test@example.invalid", GIT_COMMITTER_EMAIL="test@example.invalid")
    def test_publish_then_repeat_and_update(self):
        for fmt in ("sha1", "sha256"):
            with self.subTest(fmt=fmt), TemporaryDirectory() as tmp:
                site = Path(tmp) / "site"
                site.mkdir()
                remote = Path(tmp) / "origin.git"
                web.git("init", "-q", "--bare", f"--object-format={fmt}", remote)
                for name in web.FILES:
                    (site / name).write_bytes(b"\0asm" if name.endswith(".wasm") else b"test")
                (site / "local-only.txt").write_text("never publish")

                web.upload(site, remote, fmt)
                first = web.git("rev-parse", "gh-pages", cwd=remote)
                tree = web.git("ls-tree", "--name-only", "gh-pages", cwd=remote)
                self.assertEqual(set(tree.splitlines()), set(web.FILES))

                web.upload(site, remote, fmt)
                self.assertEqual(web.git("rev-parse", "gh-pages", cwd=remote), first)

                (site / "index.html").write_text("updated")
                web.upload(site, remote, fmt)
                self.assertEqual(web.git("rev-parse", "gh-pages^", cwd=remote), first)
                self.assertEqual(web.git("show", "gh-pages:index.html", cwd=remote), "updated")
                self.assertEqual(web.git("branch", "--list", cwd=remote), "gh-pages")

    @patch("web.git", return_value="https://github.com/other/project")
    def test_reject_unrelated_origin(self, git):
        with self.assertRaisesRegex(SystemExit, "origin"):
            web.deploy()
        git.assert_called_once_with("remote", "get-url", "--push", "origin")

    @patch("web.git", return_value=f"https://github.com/{web.REPO}.git")
    def test_reject_incomplete_or_mismatched_files(self, git):
        with TemporaryDirectory() as tmp, patch.object(web, "SITE", Path(tmp)):
            with self.assertRaisesRegex(SystemExit, "Incomplete"):
                web.deploy()
            for name in web.FILES:
                (web.SITE / name).touch()
            (web.SITE / "index.html").write_text(web.revision(web.SITE))
            (web.SITE / "game_bg.wasm").write_bytes(b"changed")
            with self.assertRaisesRegex(SystemExit, "mismatched"):
                web.deploy()
            self.assertEqual(git.call_count, 2)


if __name__ == "__main__":
    unittest.main()
