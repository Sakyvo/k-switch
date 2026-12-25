import tempfile
import unittest
from pathlib import Path

from release_version import (
    project_version,
    read_version_source,
    tauri_config_overlay,
    verify_candidate_sources,
    validate_public_tag,
)


class ReleaseVersionTest(unittest.TestCase):
    def test_version_source_reads_product_base_and_revision_separately(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "release-version.json"
            source.write_text(
                '{"baseVersion":"1.3.0","deliveryRevision":7}',
                encoding="utf-8",
            )
            self.assertEqual(read_version_source(source), ("1.3.0", 7))

    def test_candidate_sources_must_match_the_version_source(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "release-version.json").write_text(
                '{"baseVersion":"1.3.0","deliveryRevision":7}', encoding="utf-8"
            )
            (root / "package.json").write_text('{"version":"1.3.0+7"}', encoding="utf-8")
            (root / "src-tauri").mkdir()
            (root / "src-tauri/tauri.conf.json").write_text('{"version":"1.3.0+7"}', encoding="utf-8")
            (root / "src-tauri/Cargo.toml").write_text('[package]\nversion = "1.3.0+7"\n', encoding="utf-8")
            self.assertEqual(verify_candidate_sources(root), "1.3.0+7")
            (root / "src-tauri/tauri.conf.json").write_text('{"version":"1.3.0"}', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "candidate version source mismatch"):
                verify_candidate_sources(root)

    def test_candidate_projection_includes_delivery_revision(self):
        self.assertEqual(project_version("1.3.0", 7, "candidate"), "1.3.0+7")

    def test_public_projection_uses_only_user_selected_base(self):
        self.assertEqual(project_version("1.3.0", 7, "public-release"), "1.3.0")

    def test_tauri_overlay_selects_public_product_version(self):
        self.assertEqual(
            tauri_config_overlay("1.3.0", 7, "public-release"),
            {"version": "1.3.0"},
        )

    def test_public_tag_must_match_the_user_selected_base(self):
        validate_public_tag("v1.3.0", "1.3.0")
        with self.assertRaisesRegex(ValueError, "public tag must be v1.3.0"):
            validate_public_tag("v1.3.0+7", "1.3.0")

    def test_unknown_mode_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "mode must be"):
            project_version("1.3.0", 7, "release")


if __name__ == "__main__":
    unittest.main()
