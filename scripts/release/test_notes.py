#!/usr/bin/env python3
"""Tests of notes.py:  python3 -m unittest discover -s scripts/release"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import notes as n  # noqa: E402

ROADMAP = """\
## 0.9.x

- **1.2.0 Something (done):**
  - Jump hosts: a saved server through another one, at most four
    in a row.
  - Drag and drop on Wayland (issue #7), the cheap part: a setting.
  - Trash for local deleting.
- **1.2.1 Next:**
  - Other things (issue #9).
"""

NOTES = """\
Intro.

## New in 1.2.0

### Jump hosts

- **Connect through** in the server manager: a saved server through
  another one. More text.
- After a drop-out the connection is made again.

### Drag and drop on Wayland (issue #7)

- **Settings → Drag and drop** shows the window through XWayland.

### Trash

- F8 moves files to the trash.

## Requirements

- Linux.

## Known problems

- Sparse files lose their holes.
"""

MENU = 'trc!(\n "news",\n "1.2.0 jump hosts: ..."\n),'


class Check(unittest.TestCase):
    def test_agreeing_files_pass(self):
        self.assertEqual(n.problems("1.2.0", ROADMAP, NOTES, MENU), [])

    def test_missing_pieces_are_named(self):
        self.assertEqual(n.problems("1.2.0", ROADMAP, None, MENU), ["docs/releases/1.2.0.md is missing"])
        self.assertTrue(any("New in" in p for p in n.problems("1.2.0", ROADMAP, NOTES.replace("New in", "Old in"), MENU)))
        self.assertTrue(any("ROADMAP.md has no entry" in p for p in n.problems("1.3.0", ROADMAP, NOTES.replace("1.2.0", "1.3.0"), MENU.replace("1.2.0", "1.3.0"))))
        self.assertTrue(any("About dialog" in p for p in n.problems("1.2.0", ROADMAP, NOTES, "")))

    def test_an_issue_of_the_roadmap_left_out_of_the_notes_fails(self):
        # The 0.9.1 case: the Wayland work of issue #1 must be in the notes.
        notes = NOTES.replace(" (issue #7)", "")
        self.assertEqual(n.problems("1.2.0", ROADMAP, notes, MENU),
                         ["issue #7 is in the roadmap entry of 1.2.0 but not in its release notes"])
        roadmap = ROADMAP.replace(" (issue #7)", "")
        self.assertEqual(n.problems("1.2.0", roadmap, NOTES, MENU),
                         ["issue #7 is in the release notes of 1.2.0 but not in its roadmap entry"])
        # Issues of the next release do not count.
        self.assertNotIn("#9", " ".join(n.problems("1.2.0", ROADMAP, NOTES, MENU)))


class Summary(unittest.TestCase):
    def test_every_roadmap_item_and_every_note_is_in_the_summary(self):
        s = n.summary("1.2.0", ROADMAP, NOTES)
        for want in ["## Roadmap: Something (done)",
                     "- Jump hosts: a saved server through another one, at most four in a row",
                     "- Drag and drop on Wayland (issue #7), the cheap part: a setting",
                     "- Trash for local deleting",
                     "#### Jump hosts", "- Connect through: in the server manager: a saved server through another one",
                     "- After a drop-out the connection is made again",
                     "#### Drag and drop on Wayland (issue #7)",
                     "- Settings → Drag and drop: shows the window through XWayland",
                     "#### Trash", "### Known problems", "- Sparse files lose their holes"]:
            with self.subTest(want=want):
                self.assertIn(want, s)
        self.assertNotIn("Other things", s)  # the next release
        self.assertNotIn("Requirements", s)
        self.assertEqual(len(n.roadmap_entry(ROADMAP, "1.2.0")[1]), 3)

    def test_the_version_comes_from_the_workspace(self):
        self.assertEqual(n.cargo_version('[package]\nversion = "0.0.1"\n[workspace.package]\nedition = "2024"\nversion = "1.2.0"\n'), "1.2.0")


class TheRepository(unittest.TestCase):
    def test_the_current_version_agrees(self):
        version = n.cargo_version(n.read("Cargo.toml"))
        notes = n.read(f"docs/releases/{version}.md")
        self.assertEqual(n.problems(version, n.read("ROADMAP.md"), notes,
                                    n.read("crates/rolid-ui/src/app/menu.rs")), [])


if __name__ == "__main__":
    unittest.main()
