from pathlib import Path
import unittest


class OberdeskWorkflowTests(unittest.TestCase):
    def test_flutter_sdk_is_added_to_github_path(self):
        workflow = Path(".github/workflows/oberdesk-windows.yml").read_text(
            encoding="utf-8"
        )

        self.assertIn("$env:GITHUB_PATH", workflow)
        self.assertIn("$env:FLUTTER_ROOT", workflow)


if __name__ == "__main__":
    unittest.main()
