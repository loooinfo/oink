#!/usr/bin/env python3
"""Assemble verified personal-fork assets from one committed Windows package."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess

from identity import IDENTITY, encode_build
from provenance import ROOT, source_tree_sha256

UPSTREAM_BASE = '3e663a654b328193cef072972d4f26e32846cd09'
REPOSITORY = 'loooinfo/oink'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def verify_record(record, directory, version, tree, sequence=1):
    if (record.get('schema') != 1 or record.get('version') != version
            or record.get('build') != encode_build(version, sequence)
            or record.get('architecture') != 'x64'
            or record.get('source_tree_sha256') != tree
            or record.get('signing') != 'unsigned'
            or record.get('update_test_feed') is not None
            or record.get('update_test_fail_health') is not False):
        raise ValueError('Windows package does not match the personal release inputs')
    artifacts = record.get('artifacts', [])
    expected = f'Oink-{version}-windows-x64.msi'
    if len(artifacts) != 1 or artifacts[0].get('name') != expected:
        raise ValueError('Expected exactly the matching Windows x64 MSI')
    artifact = artifacts[0]
    path = directory / expected
    if path.stat().st_size != artifact.get('size') or digest(path) != artifact.get('sha256'):
        raise ValueError('MSI differs from the verified package record')
    return path


def assemble(packages, output, tag=None, sequence=1):
    if output.exists():
        raise ValueError('Choose a fresh release output directory')
    version = IDENTITY['version']
    commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    encode_build(version, sequence)
    tag = tag or f'v{version}'
    if tag not in (f'v{version}', f'v{version}-r{sequence}'):
        raise ValueError('Release tag must match the version and build sequence')
    tagged = subprocess.check_output(['git', 'rev-parse', f'{tag}^{{commit}}'], cwd=ROOT, text=True).strip()
    if tagged != commit:
        raise ValueError('Release tag must point to this checkout')
    if subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all'], cwd=ROOT):
        raise ValueError('Release assets require a clean committed checkout')
    trust = json.loads((ROOT / 'packaging/update-trust.json').read_text())
    if trust['mac']['enabled'] or any(w['enabled'] for w in trust['windows']):
        raise ValueError('Personal release must disable upstream automatic updates')
    records = list(packages.glob('*/windows-x64/release.json'))
    if len(records) != 1:
        raise ValueError('Expected one completed Windows package')
    record = json.loads(records[0].read_text())
    tree = source_tree_sha256(ROOT)
    msi = verify_record(record, records[0].parent, version, tree, sequence)
    output.mkdir(parents=True)
    shutil.copy2(msi, output / msi.name)
    shutil.copy2(records[0], output / 'release-windows.json')
    shutil.copy2(ROOT / '.github/release-notes.txt', output / 'RELEASE_NOTES.md')
    source = output / f'Oink-{version}-personal-source.zip'
    subprocess.run(['git', 'archive', '--format=zip', f'--prefix=Oink-{version}-personal/',
                    '-o', str(source.resolve()), commit], cwd=ROOT, check=True)
    artifacts = [{'name': p.name, 'size': p.stat().st_size, 'sha256': digest(p)}
                 for p in sorted(output.iterdir())]
    info = {'schema': 1, 'repository': REPOSITORY, 'version': version,
            'tag': tag, 'source_commit': commit, 'upstream_repository': 'oinkvm/oink',
            'upstream_base': UPSTREAM_BASE, 'source_tree_sha256': tree,
            'build': record['build'], 'platform': 'windows-x64',
            'signing': 'unsigned', 'automatic_updates': False, 'artifacts': artifacts}
    (output / 'BUILD_INFO.json').write_text(json.dumps(info, indent=2) + '\n')
    (output / 'SHA256SUMS').write_text(''.join(
        f'{digest(p)}  {p.name}\n' for p in sorted(output.iterdir()) if p.name != 'SHA256SUMS'))
    print(json.dumps(info, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--packages', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--tag', help='Version tag, optionally with -rN for a rebuild')
    parser.add_argument('--sequence', type=int, default=1)
    args = parser.parse_args()
    assemble(args.packages.resolve(), args.output.resolve(), args.tag, args.sequence)
