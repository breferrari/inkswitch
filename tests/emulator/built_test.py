#!/usr/bin/env python3
"""Tests built.py on folders that look like those of ESP-IDF. It needs no emulator and no ESP-IDF."""
import json
import os
import pathlib
import shutil
import tempfile
import unittest

import built

IDF = "v5.5.5"


class Builds(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve() / "a tree"
        self.build = self.root / "menu/build"
        self.image = self.build / "menu.bin"
        self.make(self.root / "common/a.c", 10)
        self.make(self.root / "menu/CMakeLists.txt", 10)
        self.make(self.root / "menu/sdkconfig.defaults", 10)
        source = str(self.root).replace(" ", "\\ ")
        self.make(self.build / "main/a.c.d", 20, f"a.obj: {source}/common/a.c \\\n {source}/menu/build/made.h /idf/x.h\n")
        self.make(self.build / "CMakeFiles/Makefile.cmake", 20, f'set(X\n  "{self.root}/menu/CMakeLists.txt"\n  "CMakeCache.txt"\n  )')
        self.make(self.build / "CMakeFiles/cmake.check_cache", 20)
        self.make(self.build / "CMakeCache.txt", 20)
        self.make(self.build / "flasher_args.json", 20)
        self.make(self.build / "sdkconfig", 20)
        self.about(self.root / "menu", IDF)
        self.make(self.image, 20)

    def make(self, file, time, text=""):
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)
        os.utime(file, (time, time))

    def about(self, project, idf):
        self.make(self.build / "project_description.json", 20, json.dumps({"project_path": str(project), "git_revision": idf}))

    def why(self, root=None):
        return built.why_not(self.image, root or self.root, IDF)

    def test_a_build_of_this_tree(self):
        self.assertIsNone(self.why())

    def test_a_tree_that_is_reached_through_a_link(self):
        link = self.root.parent / "link"
        link.symlink_to(self.root)
        self.image = link / "menu/build/menu.bin"
        self.assertIsNone(self.why(link))

    def test_a_build_that_was_copied_from_another_tree(self):
        other = self.root.parent / "other"
        shutil.copytree(self.root, other)
        self.image = other / "menu/build/menu.bin"
        self.assertIn("another tree", self.why(other))

    def test_a_source_that_is_newer_or_of_the_same_time(self):
        for time in (20, 30):
            os.utime(self.root / "common/a.c", (time, time))
            self.assertEqual(self.why(), "common/a.c is newer")

    def test_a_source_that_is_gone(self):
        (self.root / "common/a.c").unlink()
        self.assertEqual(self.why(), "common/a.c is gone since")

    def test_a_recipe_and_settings_that_are_newer(self):
        for name in ("menu/CMakeLists.txt", "menu/sdkconfig.defaults"):
            os.utime(self.root / name, (30, 30))
            self.assertEqual(self.why(), f"{name} is newer")
            os.utime(self.root / name, (10, 10))

    def test_a_new_file_in_a_folder_that_is_taken_whole(self):
        self.make(self.root / "menu/CMakeLists.txt", 10, "file(GLOB sources ${CMAKE_CURRENT_LIST_DIR}/../common/*.c)")
        self.assertIsNone(self.why())
        self.make(self.root / "common/new.c", 10)
        self.assertEqual(self.why(), "common/new.c is new, and not in it")

    def test_the_partition_table(self):
        table = self.root / "profiles/partitions.csv"
        self.make(table, 10)
        self.make(self.build / "esp-idf/partition_table/build.make", 20, f"table.bin: {str(self.root).replace(' ', chr(92) + ' ')}/profiles/partitions.csv\n")
        self.image = self.build / "partition_table/table.bin"
        self.make(self.image, 20)
        self.assertIsNone(self.why())
        os.utime(self.root / "common/a.c", (30, 30))
        self.assertIsNone(self.why(), "it is not made from this")
        os.utime(table, (30, 30))
        self.assertEqual(self.why(), "profiles/partitions.csv is newer")

    def test_the_settings_of_a_part(self):
        self.make(self.root / "menu/card/CMakeLists.txt", 10)
        self.make(self.root / "menu/card/sdkconfig.defaults", 30)
        self.assertIsNone(self.why())
        self.make(self.build / "CMakeFiles/Makefile.cmake", 20, f'"{self.root}/menu/card/CMakeLists.txt"')
        self.assertEqual(self.why(), "menu/card/sdkconfig.defaults is newer")

    def test_a_recipe_that_was_read_anew_and_changed_nothing(self):
        os.utime(self.root / "menu/CMakeLists.txt", (30, 30))
        os.utime(self.build / "CMakeFiles/cmake.check_cache", (40, 40))
        self.assertIsNone(self.why())

    def test_another_version_of_esp_idf(self):
        self.about(self.root / "menu", "v5.4")
        self.assertIn("v5.4", self.why())

    def test_a_folder_that_is_no_build(self):
        self.image.unlink()
        self.assertIn("not built", self.why())
        self.make(self.image, 20)
        (self.build / "project_description.json").unlink()
        self.assertIn("no finished build", self.why())

    def test_a_build_inside_this_one_is_not_this_one(self):
        self.make(self.root / "common/b.c", 30)
        self.make(self.build / "back/CMakeCache.txt", 20)
        self.make(self.build / "back/b.c.d", 20, f"b.obj: {str(self.root).replace(' ', chr(92) + ' ')}/common/b.c\n")
        self.assertIsNone(self.why())

    def test_the_version_of_ci_is_found(self):
        self.assertRegex(built.wanted_idf(pathlib.Path(__file__).resolve().parents[2]), r"^v\d+\.\d+")


if __name__ == "__main__":
    unittest.main()
