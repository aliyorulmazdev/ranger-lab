"""One-time snapshot migration. The live app never runs or evaluates HTML."""
import argparse
import base64
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('field', type=Path)
parser.add_argument('--local-icons', action='store_true')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
source = args.field.read_text(encoding='utf8')
def extract(key):
    return json.JSONDecoder().raw_decode(source.split(key, 1)[1])[0]
def write(name, obj):
    (root/'data'/name).write_text(json.dumps(obj, ensure_ascii=False, indent=2)+'\n',encoding='utf8')

raw=extract('const data=')
profiles=extract('const presets=')
zones=extract(',zones=')

addons=extract('const db3=')
codes='NT BB RW WW TP RG WS GW ER DI CB VK WZ WB SQ BA SH WoW C BY PW'.split()
effects=['Defense','Evasion','Accuracy','Crit','Speed','Move','Shred','Dodge','AccuracyDown','Slow','Snare','Bleed','Health','Mana','DownSmash','AirSmash','Back','Down','Air','CritDamage']

skills=[]
for i,c in enumerate(codes):
    v=raw['sk'][c]
    if args.local_icons:
        dst=root/'web/public/local-icons'
        dst.mkdir(exist_ok=True,parents=True)
        (dst/(c+'.webp')).write_bytes(base64.b64decode(v['icon']))
    item={k:v[k] for k in ['id','name','cd','key','hits','crit','targets','f','mp','hp']}
    item.update(code=c,energy=int(v['bill'].split()[0]) if v['bill'].endswith(' D') else 0,
                cost=int(v['bill'].split()[0]) if v['bill'].endswith(' P') else 0,
                durations=addons.get(c,[]),events=[x[1] for x in v['variants']])
    skills.append(item)
write('skills.json',skills)
write('frames.json',raw['frames'])
write('timing.json',extract('const observations6='))
write('effects.json',effects)
packs=[]
for i,(z,p) in enumerate(zip(zones,profiles)):
    pack=[]
    for k in range(p['count']):
        name=p['names'][k]
        m=z['atlas'][name]
        pack.append(dict(name=name,npc=m['id'],url=m['url'],role=p['roles'][k],height=m['h'],radius=m['r'],weight=p['weights'][k],position=p['layout'][k]))
    packs.append(dict(name=z['title'],id=z['zoneid'],level=z['level'],sheet=z['ap'],recommended=z['total'],dp=z['dp'],cap=z['cap'],url=z['url'],hp=p['hp'],dr=p['dr'],spread=p['spread'],speed=p['walk'],mobs=pack))
write('zones.json',packs)
