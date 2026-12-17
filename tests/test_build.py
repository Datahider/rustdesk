import unittest

import build


class OberdeskBuildFeatureTests(unittest.TestCase):
    def test_oberdesk_option_adds_cargo_feature(self):
        args = build.make_parser().parse_args(["--flutter", "--oberdesk"])

        self.assertIn("oberdesk", build.get_features(args))

    def test_default_build_does_not_add_oberdesk_feature(self):
        args = build.make_parser().parse_args(["--flutter"])

        self.assertNotIn("oberdesk", build.get_features(args))

    def test_oberdesk_windows_build_enables_visual_profile(self):
        args = build.make_parser().parse_args(["--flutter", "--oberdesk"])

        command = build.get_flutter_windows_build_command(args)

        self.assertIn("--dart-define=OBERDESK=true", command)
        self.assertTrue(command.startswith('set "OBERDESK=1" && '))

    def test_default_windows_build_keeps_upstream_visual_profile(self):
        args = build.make_parser().parse_args(["--flutter"])

        command = build.get_flutter_windows_build_command(args)

        self.assertNotIn("OBERDESK", command)

    def test_oberdesk_portable_build_enables_visual_profile(self):
        args = build.make_parser().parse_args(["--flutter", "--oberdesk"])

        command = build.get_portable_windows_build_command(args)

        self.assertTrue(command.startswith('set "OBERDESK=1" && '))

    def test_default_portable_build_keeps_upstream_visual_profile(self):
        args = build.make_parser().parse_args(["--flutter"])

        command = build.get_portable_windows_build_command(args)

        self.assertNotIn("OBERDESK", command)


if __name__ == "__main__":
    unittest.main()
