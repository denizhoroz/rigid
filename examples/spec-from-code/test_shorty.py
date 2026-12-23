import os
import pathlib
import tempfile
import unittest

import shorty


class LinksFile(unittest.TestCase):
    def setUp(self):
        # links.json lives in the current folder, so each test gets its own.
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(folder.name)
        self.file = pathlib.Path("links.json")

    def assert_stops_and_keeps_file(self, command, value):
        # Cut off halfway, empty, not text, and JSON that holds no links.
        for damaged in (b'{"abcdef": {"url": "https://exa', b"", b"\xff\xfe\x81", b"[]"):
            with self.subTest(damaged=damaged):
                self.file.write_bytes(damaged)
                with self.assertRaises(SystemExit) as stopped:
                    command(value)
                self.assertRegex(str(stopped.exception), r"^Cannot read links\.json.*$")
                self.assertEqual(self.file.read_bytes(), damaged)

    def test_add_with_damaged_file(self):
        self.assert_stops_and_keeps_file(shorty.add, "https://example.com")

    def test_open_with_damaged_file(self):
        self.assert_stops_and_keeps_file(shorty.open_link, "abcdef")

    def test_add_without_file(self):
        code = shorty.add("https://example.com")
        self.assertEqual(shorty.open_link(code), "https://example.com")


if __name__ == "__main__":
    unittest.main()
