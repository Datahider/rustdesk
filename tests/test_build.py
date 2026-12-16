import unittest

import build


class OberdeskBuildFeatureTests(unittest.TestCase):
    def test_oberdesk_option_adds_cargo_feature(self):
        args = build.make_parser().parse_args(["--flutter", "--oberdesk"])

        self.assertIn("oberdesk", build.get_features(args))

    def test_default_build_does_not_add_oberdesk_feature(self):
        args = build.make_parser().parse_args(["--flutter"])

        self.assertNotIn("oberdesk", build.get_features(args))


if __name__ == "__main__":
    unittest.main()
