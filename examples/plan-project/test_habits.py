import contextlib
import io
import tempfile
import unittest
from datetime import date
from pathlib import Path
from unittest import mock

import habits


class HabitsTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.data = Path(folder.name) / "habits.json"
        patch = mock.patch.object(habits, "DATA", self.data)
        patch.start()
        self.addCleanup(patch.stop)

    def set_today(self, day):
        patch = mock.patch.object(habits, "date", mock.Mock(today=lambda: date.fromisoformat(day)))
        patch.start()
        self.addCleanup(patch.stop)

    def run_habits(self, *args):
        """Run the command and return what it printed."""
        # The encoding Windows uses when the output goes to a file
        out = io.TextIOWrapper(io.BytesIO(), encoding="cp1252")
        with contextlib.redirect_stdout(out):
            habits.main(args)
        out.seek(0)
        return out.read()

    def fail_habits(self, *args):
        """Run a command that must fail and return its error message."""
        err = io.StringIO()
        with contextlib.redirect_stderr(err), self.assertRaises(SystemExit) as caught:
            habits.main(args)
        self.assertNotIn(caught.exception.code, (None, 0))
        # sys.exit(message) leaves printing to the interpreter, argparse prints itself
        return f"{caught.exception.code}{err.getvalue()}"

    def test_add_confirms(self):
        self.assertIn("Read", self.run_habits("add", "Read"))

    def test_add_existing(self):
        self.run_habits("add", "Read")
        self.assertIn('"Read" already exists', self.fail_habits("add", " Read "))

    def test_add_keeps_other_habits(self):
        self.run_habits("add", "読書")
        self.run_habits("add", "Run")
        self.assertEqual(habits.load(), {"読書": [], "Run": []})

    def test_add_empty(self):
        for name in ("", "  "):
            self.assertIn("empty", self.fail_habits("add", name))
        self.assertFalse(self.data.exists())

    def test_unreadable_file(self):
        for content in (b"not json", b"\xff", b"[]", b'{"Read": 3}'):
            self.data.write_bytes(content)
            self.assertIn(str(self.data), self.fail_habits("add", "Run"))
            self.assertEqual(self.data.read_bytes(), content)

    def test_done_confirms(self):
        self.set_today("2026-01-30")
        self.run_habits("add", "Read")
        printed = self.run_habits("done", "Read")
        self.assertIn("Read", printed)
        self.assertIn("2026-01-30", printed)
        self.assertEqual(habits.load(), {"Read": ["2026-01-30"]})

    def test_done_twice(self):
        self.set_today("2026-01-30")
        self.run_habits("add", "Read")
        self.run_habits("done", "Read")
        before = self.data.read_bytes()
        self.assertIn("already done", self.run_habits("done", "Read"))
        self.assertEqual(self.data.read_bytes(), before)

    def test_done_unknown(self):
        self.run_habits("add", "Read")
        before = self.data.read_bytes()
        self.assertIn("Raed", self.fail_habits("done", "Raed"))
        self.assertEqual(self.data.read_bytes(), before)

    def test_done_next_day(self):
        self.run_habits("add", "Read")
        self.set_today("2026-01-31")
        self.run_habits("done", "Read")
        self.set_today("2026-02-01")
        self.assertIn("2026-02-01", self.run_habits("done", "Read"))
        self.assertEqual(habits.load(), {"Read": ["2026-01-31", "2026-02-01"]})


if __name__ == "__main__":
    unittest.main()
