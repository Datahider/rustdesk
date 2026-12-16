from pathlib import Path
import unittest


class OberdeskWorkflowTests(unittest.TestCase):
    def test_flutter_sdk_is_added_to_github_path(self):
        workflow = Path(".github/workflows/oberdesk-windows.yml").read_text(
            encoding="utf-8"
        )

        self.assertIn(
            r"($env:FLUTTER_ROOT + '\bin') | Out-File -FilePath "
            r"$env:GITHUB_PATH",
            workflow,
        )


if __name__ == "__main__":
    unittest.main()
