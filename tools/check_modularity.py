#!/usr/bin/env python3
"""Enforce small production modules and an opt-in GPU dependency boundary."""
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
LINE_LIMIT = 400
LAYERS = {
    'kernix-core': set(),
    'kernix-ops': {'kernix-core'},
    'kernix-vulkan': {'kernix-core', 'kernix-ops'},
    'kernix': {'kernix-core', 'kernix-ops', 'kernix-vulkan'},
}


def violations(root):
    for package in sorted((root / 'crates').glob('*/Cargo.toml')):
        manifest = tomllib.loads(package.read_text(encoding='utf-8'))
        name = manifest['package']['name']
        if name not in LAYERS:
            yield f'{name}: define its dependency direction in LAYERS'
            continue
        for section in [manifest, *manifest.get('target', {}).values()]:
            for key, spec in section.get('dependencies', {}).items():
                dep = spec.get('package', key) if isinstance(spec, dict) else key
                if dep in LAYERS and dep not in LAYERS[name]:
                    yield f'{name}: forbidden dependency on {dep}'
        for file in sorted((package.parent / 'src').rglob('*.rs')):
            lines = file.read_text(encoding='utf-8').splitlines()
            if len(lines) > LINE_LIMIT:
                yield f'{file.relative_to(root)}: {len(lines)} lines, split by responsibility'
            if any(re.match(r'\s*include!\s*\(', line) for line in lines):
                yield f'{file.relative_to(root)}: use module boundaries instead of source inclusion'


def main():
    errors = list(violations(ROOT))
    for mode in [[], ['--no-default-features']]:
        command = ['cargo', 'tree', '--locked', '-p', 'kernix', '--edges', 'normal',
                   '--prefix', 'none', *mode]
        tree = subprocess.check_output(command, cwd=ROOT, text=True)
        for row in tree.splitlines():
            if row.startswith(('wgpu ', 'kernix-vulkan ')):
                errors.append(f'CPU build pulled in {row}')
    if errors:
        sys.exit('\n'.join(errors))
    print(f'Production modules <= {LINE_LIMIT} lines, layering and CPU dependency graphs verified')


if __name__ == '__main__':
    main()
