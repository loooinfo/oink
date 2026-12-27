import hashlib
from pathlib import Path
import tempfile
import unittest

from fork_release import next_version, verify_record
from identity import encode_build


class PersonalReleaseTests(unittest.TestCase):
    def test_fork_patch_tracks_upstream_instead_of_previous_fork(self):
        self.assertEqual(next_version('0.3.8'), '0.3.9')
        self.assertEqual(next_version('0.3.9'), '0.3.10')
        self.assertEqual(next_version('1.2.0'), '1.2.1')

    def test_mac_requires_both_archives_matching_source_and_native_launch(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            artifacts = []
            for extension in ['dmg', 'zip']:
                path = directory / f'Oink-0.3.9-macos-arm64.{extension}'
                path.write_bytes(extension.encode())
                artifacts.append({'name': path.name, 'size': path.stat().st_size,
                                  'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
            record = {'schema': 1, 'version': '0.3.9', 'build': encode_build('0.3.9', 1),
                      'architecture': 'arm64', 'source_tree_sha256': 'a' * 64,
                      'signing': 'ad-hoc', 'notarized': False, 'update_policy': 'manual-only',
                      'launch_smoke': {'status': 'passed', 'seconds': 10, 'signed': True},
                      'artifacts': artifacts}
            self.assertEqual(len(verify_record(record, directory, '0.3.9', 'a' * 64,
                                             platform='macos-arm64')), 2)
            for change in [{'architecture': 'x64'}, {'signing': 'unsigned'},
                           {'source_tree_sha256': 'b' * 64}, {'launch_smoke': {}},
                           {'update_policy': 'feed-v2'}, {'artifacts': artifacts[:1]},
                           {'artifacts': artifacts + [{'name': '../untrusted.dmg'}]}]:
                with self.subTest(change=change), self.assertRaises(ValueError):
                    verify_record({**record, **change}, directory, '0.3.9', 'a' * 64,
                                  platform='macos-arm64')
            (directory / artifacts[0]['name']).write_bytes(b'tampered')
            with self.assertRaises(ValueError):
                verify_record(record, directory, '0.3.9', 'a' * 64, platform='macos-arm64')

    def test_revision_two_requires_matching_build_sequence(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            path = directory / 'Oink-0.3.8-windows-x64.msi'
            path.write_bytes(b'verified revision two package')
            record = {'schema': 1, 'version': '0.3.8', 'build': encode_build('0.3.8', 2),
                      'architecture': 'x64', 'source_tree_sha256': 'a' * 64,
                      'signing': 'unsigned', 'update_test_feed': None, 'update_test_fail_health': False,
                      'artifacts': [{'name': path.name, 'size': path.stat().st_size,
                                     'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}]}
            self.assertEqual(verify_record(record, directory, '0.3.8', 'a' * 64, 2), path)
            with self.assertRaises(ValueError):
                verify_record(record, directory, '0.3.8', 'a' * 64)
            with self.assertRaises(ValueError):
                verify_record({**record, 'build': encode_build('0.3.8', 1)},
                              directory, '0.3.8', 'a' * 64, 2)

    def test_intel_cross_build_requires_native_plugin_tests_and_signed_arm64_components(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            artifacts = []
            for extension in ['dmg', 'zip']:
                path = directory / f'Oink-0.3.9-macos-arm64.{extension}'
                path.write_bytes(extension.encode())
                artifacts.append({'name': path.name, 'size': path.stat().st_size,
                                  'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
            roles = ['backend', 'agent', 'crash_collector', 'file_provider_manager',
                     'ui', 'file_provider_extension', 'finder_sync', 'paste_helper']
            record = {'schema': 1, 'version': '0.3.9', 'build': encode_build('0.3.9', 2),
                      'architecture': 'arm64', 'source_tree_sha256': 'a' * 64,
                      'signing': 'ad-hoc', 'notarized': False, 'update_policy': 'manual-only',
                      'cross_compiled': True, 'build_host_architecture': 'x86_64',
                      'audio_plugin_tests': {'status': 'passed', 'architecture': 'x86_64'},
                      'components': [{'role': role, 'architecture': 'arm64',
                                      'signature_verified': True} for role in roles],
                      'launch_smoke': {'status': 'not-run', 'reason': 'cross-compiled',
                                       'host_architecture': 'x86_64', 'target_architecture': 'arm64'},
                      'artifacts': artifacts}
            self.assertEqual(len(verify_record(record, directory, '0.3.9', 'a' * 64, 2,
                                              platform='macos-arm64')), 2)
            for change in [{'cross_compiled': False}, {'build_host_architecture': 'arm64'},
                           {'audio_plugin_tests': {'status': 'not-run', 'architecture': 'x86_64'}},
                           {'launch_smoke': {'status': 'passed', 'seconds': 10, 'signed': True}},
                           {'components': record['components'][:-1]},
                           {'components': [{**c, 'architecture': 'x86_64'} for c in record['components']]},
                           {'components': [{**c, 'signature_verified': False} for c in record['components']]}]:
                with self.subTest(change=change), self.assertRaises(ValueError):
                    verify_record({**record, **change}, directory, '0.3.9', 'a' * 64, 2,
                                  platform='macos-arm64')

    def test_package_tampering_wrong_version_and_unexpected_artifacts_are_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            path = directory / 'Oink-0.3.8-windows-x64.msi'
            path.write_bytes(b'verified package')
            record = {'schema': 1, 'version': '0.3.8', 'build': encode_build('0.3.8', 1),
                      'architecture': 'x64', 'source_tree_sha256': 'a' * 64,
                      'signing': 'unsigned', 'update_test_feed': None, 'update_test_fail_health': False,
                      'artifacts': [{'name': path.name, 'size': path.stat().st_size,
                                     'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}]}
            self.assertEqual(verify_record(record, directory, '0.3.8', 'a' * 64), path)
            for change in [{'version': '0.3.7'}, {'source_tree_sha256': 'b' * 64},
                           {'build': encode_build('0.3.8', 2)}, {'artifacts': []},
                           {'update_test_feed': 'http://localhost'}, {'architecture': 'arm64'}]:
                with self.subTest(change=change), self.assertRaises(ValueError):
                    verify_record({**record, **change}, directory, '0.3.8', 'a' * 64)
            path.write_bytes(b'tampered package')
            with self.assertRaises(ValueError):
                verify_record(record, directory, '0.3.8', 'a' * 64)
