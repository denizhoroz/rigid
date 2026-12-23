import contextlib
import io
import json
import tempfile
import unittest
from datetime import date
from pathlib import Path
from unittest import mock

import habits


def run(*argv):
    """Run the program and return its exit code and everything it printed."""
    output = io.StringIO()
    code = 0
    with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
        try:
            habits.main(argv)
        except SystemExit as stop:
            code = stop.code
            if isinstance(code, str):  # sys.exit("message") prints it and exits with 1
                print(code)
                code = 1
    return code or 0, output.getvalue()


class ProgramTest(unittest.TestCase):
    def test_no_command_prints_the_help(self):
        code, output = run()
        self.assertEqual(code, 0)
        self.assertIn("Habits", output)
        self.assertIn("usage: python -m habits", output)

    def test_unknown_command_is_an_error(self):
        code, output = run("nonsense")
        self.assertNotEqual(code, 0)
        self.assertIn("nonsense", output)


class DataFileTest(unittest.TestCase):
    """Keeps the data file in a temporary folder, away from the real one."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.file = Path(folder.name) / ".habits.json"
        patch = mock.patch.object(habits, "DATA_FILE", self.file)
        patch.start()
        self.addCleanup(patch.stop)

    def saved(self):
        return json.loads(self.file.read_text(encoding="utf-8"))


class AddTest(DataFileTest):
    def test_adds_a_habit_and_keeps_the_earlier_ones(self):
        code, output = run("add", "Read")
        self.assertEqual(code, 0)
        self.assertIn("Read", output)
        run("add", "Çay içme")
        self.assertEqual(self.saved(), {"Read": [], "Çay içme": []})

    def test_missing_or_blank_name_saves_nothing(self):
        for argv in (["add"], ["add", "  "]):
            code, output = run(*argv)
            self.assertNotEqual(code, 0)
            self.assertIn("name", output)
        self.assertFalse(self.file.exists())

    def test_used_name_is_an_error_and_keeps_the_habit(self):
        self.file.write_text('{"Read": ["2026-01-01"]}', encoding="utf-8")
        code, output = run("add", " Read ")
        self.assertNotEqual(code, 0)
        self.assertIn("Read", output)
        self.assertEqual(self.saved(), {"Read": ["2026-01-01"]})

    def test_unreadable_data_is_an_error_and_is_left_as_it_is(self):
        for content in (b"random text", b"", b"\xff\xfe", b"[]", b'{"Read": 5}'):
            self.file.write_bytes(content)
            code, output = run("add", "Walk")
            self.assertNotEqual(code, 0)
            self.assertIn(str(self.file), output)
            self.assertEqual(self.file.read_bytes(), content)


class DoneTest(DataFileTest):
    def test_saves_today_and_keeps_the_rest(self):
        self.file.write_text('{"Read": ["2026-01-01"], "Walk": []}', encoding="utf-8")
        code, output = run("done", "Read")
        self.assertEqual(code, 0)
        self.assertIn("Read", output)
        self.assertEqual(self.saved(), {"Read": ["2026-01-01", date.today().isoformat()], "Walk": []})

    def test_second_mark_on_the_same_day_changes_nothing(self):
        run("add", "Read")
        run("done", "Read")
        code, output = run("done", "Read")
        self.assertEqual(code, 0)
        self.assertIn("already done", output)
        self.assertEqual(self.saved(), {"Read": [date.today().isoformat()]})

    def test_unknown_habit_is_an_error_and_saves_nothing(self):
        run("add", "Read")
        code, output = run("done", "Nonsense")
        self.assertNotEqual(code, 0)
        self.assertIn("Nonsense", output)
        self.assertEqual(self.saved(), {"Read": []})


if __name__ == "__main__":
    unittest.main()
