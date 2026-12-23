import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).with_name("shorty.py")


class SavedLinksTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.db = self.folder / "links.json"

    def run_shorty(self, *args):
        return subprocess.run(
            [sys.executable, str(SCRIPT), *args], cwd=self.folder, capture_output=True, text=True
        )

    def test_damaged_file_shows_an_error_and_is_left_unchanged(self):
        self.run_shorty("add", "https://a.example")
        cut_off = self.db.read_bytes()[:-1]
        for damaged in (cut_off, b"", b"\x81\xff", b"[]"):
            for args in (("add", "https://b.example"), ("open", "abcdef")):
                with self.subTest(damaged=damaged, command=args[0]):
                    self.db.write_bytes(damaged)
                    result = self.run_shorty(*args)
                    self.assertEqual(result.returncode, 1)
                    self.assertEqual(result.stdout, "")
                    self.assertEqual(
                        result.stderr,
                        "Cannot read links.json. It was left unchanged: repair it or move it away, then try again\n",
                    )
                    self.assertEqual(self.db.read_bytes(), damaged)

    def test_open_without_a_file_shows_unknown_code(self):
        result = self.run_shorty("open", "abcdef")
        self.assertEqual((result.returncode, result.stderr), (1, "Unknown code\n"))
        self.assertFalse(self.db.exists())

    def test_add_without_a_file_creates_it(self):
        code = self.run_shorty("add", "https://a.example").stdout.strip()
        self.assertTrue(self.db.exists())
        self.assertEqual(self.run_shorty("open", code).stdout, "https://a.example\n")
