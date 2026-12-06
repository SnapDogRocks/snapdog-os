"""The image must not package an older SnapDog without the KNX OS contract."""

import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
CHECK = ROOT / "buildroot/scripts/check-knx-os-contract"


class KnxOsContractTest(unittest.TestCase):
    def test_requires_contract_marker(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = pathlib.Path(directory) / "snapdog"
            binary.write_bytes(b"\x7fELF\x00old server\x00")
            old = subprocess.run([CHECK, binary], capture_output=True, check=False)
            self.assertNotEqual(old.returncode, 0)
            self.assertIn(b"update the pinned SnapDog release", old.stderr)
            binary.write_bytes(b"\x7fELF\x00SNAPDOG_KNX_OS_CONTRACT_3\x00")
            obsolete = subprocess.run([CHECK, binary], capture_output=True, check=False)
            self.assertNotEqual(obsolete.returncode, 0)
            binary.write_bytes(b"\x7fELF\x00SNAPDOG_KNX_OS_CONTRACT_4\x00")
            new = subprocess.run([CHECK, binary], capture_output=True, check=False)
            self.assertEqual(new.returncode, 0, new.stderr)

    def test_missing_binary_is_rejected(self):
        result = subprocess.run([CHECK, "/nonexistent/snapdog"], capture_output=True, check=False)
        self.assertNotEqual(result.returncode, 0)

    def test_server_and_client_pin_the_same_verified_archive(self):
        package = ROOT / "buildroot/package"
        client = (package / "snapdog-client/snapdog-client.hash").read_text()
        server = (package / "snapdog-server/snapdog-server.hash").read_text()
        hashes = lambda text: [line for line in text.splitlines() if line.startswith("sha256  ")]
        self.assertEqual(hashes(client), hashes(server))
        self.assertEqual(len(hashes(server)), 1)

    def test_release_binaries_are_excluded_from_target_stripping(self):
        config = (ROOT / "buildroot/configs/override.conf").read_text()
        exclusions = [
            line.split("=", 1)[1].strip('"').split()
            for line in config.splitlines()
            if line.startswith("BR2_STRIP_EXCLUDE_FILES=")
        ]
        self.assertEqual(len(exclusions), 1)
        self.assertTrue({"snapdog", "snapdog-client"}.issubset(exclusions[0]))


if __name__ == "__main__":
    unittest.main()
