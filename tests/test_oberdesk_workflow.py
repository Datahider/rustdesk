from pathlib import Path
import unittest


class OberdeskWorkflowTests(unittest.TestCase):
    def setUp(self):
        self.workflow = Path(".github/workflows/oberdesk-windows.yml").read_text(
            encoding="utf-8"
        )

    def test_unzip_is_installed_before_flutter(self):
        unzip = self.workflow.index("choco install unzip")
        flutter = self.workflow.index("uses: subosito/flutter-action")

        self.assertLess(unzip, flutter)

    def test_flutter_sdk_is_added_to_github_path(self):
        self.assertIn(
            r"($env:FLUTTER_ROOT + '\bin') | Out-File -FilePath "
            r"$env:GITHUB_PATH",
            self.workflow,
        )


if __name__ == "__main__":
    unittest.main()
