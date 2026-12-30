"""Produce a compact Markdown benchmark for a local run or CI."""
import json
from pathlib import Path
import sys

skills = json.loads(Path('data/skills.json').read_text(encoding='utf-8'))
run = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8-sig'))

def seconds(frames):
    return f'{frames/60:.2f}s' if frames else 'timeout'

print('## Event simulation ·',run['version'])
print(f"{run['screened']:,} screened · {run['candidates']:,} unique candidates · {run['simulations']:,} trials")
print('\n|Rank|Source|Training score|Test P50|Test P90|Clears|Sequence|')
print('|---:|---|---:|---:|---:|---:|---|')
for i,v in enumerate(run['picks'],1):
    t=v['test']
    chain=' '.join(skills[j]['code'] for j in v['route']['skills'])
    print(f"|{i}|{v['name']}|{v['train']['score']/60:.2f}|{seconds(t['median'])}|{seconds(t['p90'])}|{t['complete']}/{len(t['times'])}|{chain}|")
