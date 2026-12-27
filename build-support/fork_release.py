#!/usr/bin/env python3
"""Verify native fork packages and assemble one matching two-platform release."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess

from identity import IDENTITY, encode_build
from provenance import ROOT, source_tree_sha256

REPOSITORY = 'loooinfo/oink'
PLATFORMS = ('windows-x64', 'macos-arm64')


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def next_version(version):
    major, minor, patch = map(int, version.split('.'))
    return f'{major}.{minor}.{patch + 1}'


def release_inputs(tag, sequence):
    version = IDENTITY['version']
    upstream = json.loads((ROOT / 'packaging/fork-upstream.json').read_text())
    if version != next_version(upstream['version']):
        raise ValueError('Fork version must be exactly upstream version + 0.0.1')
    base = json.loads(subprocess.check_output(
        ['git', 'show', upstream['commit'] + ':packaging/identity.json'], cwd=ROOT, text=True))
    if base['version'] != upstream['version'] or upstream['tag'] != 'v' + base['version']:
        raise ValueError('Upstream version must match the recorded upstream commit and tag')
    subprocess.run(['git', 'merge-base', '--is-ancestor', upstream['commit'], 'HEAD'], cwd=ROOT, check=True)
    encode_build(version, sequence)
    tag = tag or f'v{version}'
    if tag != f'v{version}':
        raise ValueError('Release tag must match the fork version; rebuilds use a build sequence')
    commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    tagged = subprocess.check_output(['git', 'rev-parse', f'{tag}^{{commit}}'], cwd=ROOT, text=True).strip()
    if tagged != commit:
        raise ValueError('Release tag must point to this checkout')
    if subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all'], cwd=ROOT):
        raise ValueError('Release assets require a clean committed checkout')
    trust = json.loads((ROOT / 'packaging/update-trust.json').read_text())
    if trust['mac']['enabled'] or any(w['enabled'] for w in trust['windows']):
        raise ValueError('Personal release must disable upstream automatic updates')
    return version, tag, commit, upstream, source_tree_sha256(ROOT)


def verify_record(record, directory, version, tree, sequence=1, platform='windows-x64'):
    if platform not in PLATFORMS:
        raise ValueError('Unsupported personal release platform')
    mac = platform == 'macos-arm64'
    if (record.get('schema') != 1 or record.get('version') != version
            or record.get('build') != encode_build(version, sequence)
            or record.get('architecture') != ('arm64' if mac else 'x64')
            or record.get('source_tree_sha256') != tree):
        raise ValueError('Package does not match the personal release inputs')
    if mac:
        smoke = record.get('launch_smoke', {})
        native = (record.get('cross_compiled', False) is False
                  and smoke.get('status') == 'passed' and smoke.get('seconds') == 10
                  and smoke.get('signed') is True)
        component_roles = {'backend', 'agent', 'crash_collector', 'file_provider_manager',
                           'ui', 'file_provider_extension', 'finder_sync', 'paste_helper'}
        components = record.get('components', [])
        cross = (record.get('cross_compiled') is True
                 and record.get('build_host_architecture') == 'x86_64'
                 and record.get('audio_plugin_tests') == {'status': 'passed', 'architecture': 'x86_64'}
                 and smoke == {'status': 'not-run', 'reason': 'cross-compiled',
                               'host_architecture': 'x86_64', 'target_architecture': 'arm64'}
                 and len(components) == len(component_roles)
                 and {c.get('role') for c in components} == component_roles
                 and all(c.get('architecture') == 'arm64'
                         and c.get('signature_verified') is True for c in components))
        if (record.get('signing') != 'ad-hoc' or record.get('notarized') is not False
                or record.get('update_policy') != 'manual-only'
                or not (native or cross)):
            raise ValueError('Expected a verified ad-hoc Mac package with explicit native or cross-build checks')
        expected = [f'Oink-{version}-macos-arm64.dmg', f'Oink-{version}-macos-arm64.zip']
    else:
        if (record.get('signing') != 'unsigned'
                or record.get('update_test_feed') is not None
                or record.get('update_test_fail_health') is not False):
            raise ValueError('Expected an unsigned Windows package without test update overrides')
        expected = [f'Oink-{version}-windows-x64.msi']
    artifacts = record.get('artifacts', [])
    if sorted(a.get('name', '') for a in artifacts) != sorted(expected):
        raise ValueError('Expected exactly the matching native release artifacts')
    paths = []
    for artifact in artifacts:
        path = directory / artifact['name']
        if path.stat().st_size != artifact.get('size') or digest(path) != artifact.get('sha256'):
            raise ValueError('Artifact differs from the verified package record')
        paths.append(path)
    return paths if mac else paths[0]


def stage(packages, output, platform, tag=None, sequence=1):
    version, _, _, _, tree = release_inputs(tag, sequence)
    records = list(packages.glob('*/' + platform + '/release.json'))
    if len(records) != 1:
        raise ValueError('Expected one completed native package')
    record = json.loads(records[0].read_text())
    verified = verify_record(record, records[0].parent, version, tree, sequence, platform)
    paths = verified if isinstance(verified, list) else [verified]
    output.mkdir(parents=True, exist_ok=False)
    for path in paths:
        shutil.copy2(path, output / path.name)
    shutil.copy2(records[0], output / f'release-{platform}.json')


def assemble(downloads, output, tag=None, sequence=1):
    version, tag, commit, upstream, tree = release_inputs(tag, sequence)
    if output.exists():
        raise ValueError('Choose a fresh release output directory')
    verified = []
    records = {}
    for platform in PLATFORMS:
        paths = list(downloads.rglob(f'release-{platform}.json'))
        if len(paths) != 1:
            raise ValueError(f'Expected exactly one staged {platform} package')
        path = paths[0]
        record = json.loads(path.read_text())
        assets = verify_record(record, path.parent, version, tree, sequence, platform)
        verified.extend(assets if isinstance(assets, list) else [assets])
        verified.append(path)
        records[platform] = record
    output.mkdir(parents=True)
    for path in verified:
        shutil.copy2(path, output / path.name)
    shutil.copy2(ROOT / '.github/release-notes.txt', output / 'RELEASE_NOTES.md')
    source = output / f'Oink-{version}-personal-source.zip'
    subprocess.run(['git', 'archive', '--format=zip', f'--prefix=Oink-{version}-personal/',
                    '-o', str(source.resolve()), commit], cwd=ROOT, check=True)
    artifacts = [{'name': p.name, 'size': p.stat().st_size, 'sha256': digest(p)}
                 for p in sorted(output.iterdir())]
    info = {'schema': 2, 'repository': REPOSITORY, 'version': version,
            'tag': tag, 'source_commit': commit, 'upstream_repository': upstream['repository'],
            'upstream_base': upstream['commit'], 'upstream_version': upstream['version'],
            'upstream_tag': upstream['tag'], 'source_tree_sha256': tree,
            'build': encode_build(version, sequence), 'platforms': records,
            'automatic_updates': False, 'artifacts': artifacts}
    (output / 'BUILD_INFO.json').write_text(json.dumps(info, indent=2) + '\n')
    (output / 'SHA256SUMS').write_text(''.join(
        f'{digest(p)}  {p.name}\n' for p in sorted(output.iterdir()) if p.name != 'SHA256SUMS'))
    print(json.dumps(info, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['stage', 'assemble'])
    parser.add_argument('--packages', type=Path)
    parser.add_argument('--downloads', type=Path)
    parser.add_argument('--platform', choices=PLATFORMS)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--tag')
    parser.add_argument('--sequence', type=int, default=1)
    args = parser.parse_args()
    if args.command == 'stage':
        if args.packages is None or args.platform is None:
            parser.error('stage requires --packages and --platform')
        stage(args.packages.resolve(), args.output.resolve(), args.platform, args.tag, args.sequence)
    else:
        if args.downloads is None:
            parser.error('assemble requires --downloads')
        assemble(args.downloads.resolve(), args.output.resolve(), args.tag, args.sequence)
