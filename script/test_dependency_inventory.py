import unittest

from dependency_inventory import build_spdx_sbom


class SpdxRegistryMetadataTests(unittest.TestCase):
    def test_cargo_download_uri_and_legacy_license(self):
        inventory = {"packages": [{
            "ecosystem": "cargo",
            "name": "ctrlc",
            "version": "3.5.3",
            "source": "crates.io",
            "license": "MIT/Apache-2.0",
        }]}
        package = build_spdx_sbom(inventory)["packages"][1]
        for field, expected in {
            "downloadLocation": "https://crates.io/api/v1/crates/ctrlc/3.5.3/download",
            "licenseDeclared": "MIT OR Apache-2.0",
            "licenseConcluded": "MIT OR Apache-2.0",
        }.items():
            with self.subTest(field=field):
                self.assertEqual(package[field], expected)
        self.assertEqual(inventory["packages"][0]["license"], "MIT/Apache-2.0")

    def test_document_identifies_root_package(self):
        sbom = build_spdx_sbom({"packages": []})
        self.assertIn({
            "spdxElementId": sbom["SPDXID"],
            "relationshipType": "DESCRIBES",
            "relatedSpdxElement": sbom["packages"][0]["SPDXID"],
        }, sbom["relationships"])

    def test_non_cargo_source_and_valid_license_are_preserved(self):
        inventory = {"packages": [{
            "ecosystem": "swiftpm",
            "name": "Sparkle",
            "version": "2.10.1",
            "source": "https://github.com/sparkle-project/Sparkle",
            "license": "MIT",
        }]}
        package = build_spdx_sbom(inventory)["packages"][1]
        self.assertEqual(package["downloadLocation"], inventory["packages"][0]["source"])
        self.assertEqual(package["licenseDeclared"], "MIT")
