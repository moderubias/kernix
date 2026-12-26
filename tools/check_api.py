#!/usr/bin/env python3
"""Gate source compatibility against a fixed release, retaining JSON run evidence."""
import argparse
import json
import os
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline',default='v0.13.0')
    parser.add_argument('--output',type=Path,default=ROOT/'web/api-compatibility.json')
    args=parser.parse_args()
    revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    dirty_before=bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip())
    baseline=subprocess.check_output(['git','rev-parse',args.baseline+'^{commit}'],cwd=ROOT,text=True).strip()
    version=subprocess.check_output(['cargo','semver-checks','--version'],cwd=ROOT,text=True).strip()
    runs=[]
    # Keep the historical CPU floor and check all four crates since Vulkan shipped.
    series = subprocess.check_output(
        ['git', 'rev-parse', 'v0.14.0^{commit}'], cwd=ROOT, text=True
    ).strip()
    for floor, flags in [(baseline, ['--exclude', 'kernix-vulkan']), (series, [])]:
        for profile, features in [('all-features', ['--all-features']),
                                  ('no-default-features', ['--only-explicit-features'])]:
            command = ['cargo', 'semver-checks', '--workspace', *flags, '--baseline-rev', floor,
                       '--release-type', 'patch', '--color', 'never', *features]
            result = subprocess.run(command, cwd=ROOT, text=True, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, env=os.environ)
            runs.append(dict(profile=profile, baseline=floor, command=command,
                             exit_code=result.returncode, diagnostics=result.stdout))
            print(floor[:8], profile, 'passed' if result.returncode == 0 else 'FAILED', flush=True)
            if result.returncode:
                print(result.stdout, flush=True)
    # The tool has no stable structured findings mode. Retain full diagnostics
    # without parsing human text into invented structured API findings.
    revision_after=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    dirty_after=bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip())
    source_changed=revision_after!=revision
    report=dict(schema_version=1,tool=version,revision=revision,revision_after=revision_after,baseline=baseline,
                working_tree_dirty=dirty_before or dirty_after,source_changed_during_check=source_changed,runs=runs,
                passed=not source_changed and all(run['exit_code']==0 for run in runs))
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    raise SystemExit(0 if report['passed'] else 1)


if __name__=='__main__':main()
