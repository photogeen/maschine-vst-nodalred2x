from pathlib import Path
import json,re
params={p['key']:p for p in json.load(open('upstream/params.json'))['params']}
for k,o in [('panic',['Off','Panic']),('random',['Off','Random']),('pedal',['Off','Hold'])]:
 params[k]=dict(name=k.upper(),options=o,default=o[0])

for k,lo,hi in [('pitch',-8192,8191),('mod',0,127),('preset',0,98),('bank',0,63)]:
 params[k]=dict(name=k.upper(),min=lo,max=hi,default=0)
rows=[
('PLAY','bank preset gain random VoiceMode Portamento Unison unison_detune'),
('CONTROL','pitch bend_range mod ModWheelDest OctaveShift Auto pedal panic'),
('OSCILLATORS','O1Waveform PW FmDepth Mix O2Waveform O2Pitch O2PitchFine O2Keytrack'),
('FILTER','Cutoff Resonance FilterType FilterKeytrack FilterEnvAmount FilterVelocity Distortion Sync'),
('ENVELOPES','FilterEnvA FilterEnvD FilterEnvS FilterEnvR AmpEnvA AmpEnvD AmpEnvS AmpEnvR'),
('MODULATION','ModEnvA ModEnvD ModEnvLevel ModEnvDest Gain RingMod Lfo1Rate lfo1_sync'),
('LFO / ARP','Lfo1Waveform Lfo1Level Lfo1Dest Lfo2Dest Lfo2Rate ArpRange lfo2_sync ArpRangeSens'),
('MORPH 1','O2Pitch O2PitchFine Mix PW FmDepth Cutoff Resonance FilterEnvAmount'),
('MORPH 2','FilterEnvA FilterEnvD FilterEnvS FilterEnvR AmpEnvA AmpEnvD AmpEnvS AmpEnvR'),
('MORPH 3','Portamento Gain ModEnvA ModEnvD ModEnvLevel Lfo1Rate Lfo1Level Lfo2Rate')]
pages=[(t,[i+('Sens' if 'MORPH' in t else '') for i in r.split()]) for t,r in rows]
ids=sum([r for t,r in pages],[])
hdr=Path('upstream/src/dsp/nodalred2x_params.h').read_text()
fields=re.findall(r'\{"(\w+)"',hdr)
assert len(set(ids))==len(ids)==80 and set(fields)<=set(ids)
raw=[int(x) for x in re.findall(r'^\s*(\d+),?',Path('upstream/src/gearmulator/claudia/n2x/n2xLib/n2xstate.cpp').read_text().split('g_singleDefault[] =')[1].split('};')[0],re.M)]
assert len(raw)==66
short={'gain':'Master','Gain':'Amp Gain','unison_detune':'Detune','O2Keytrack':'Key Track','FilterKeytrack':'Tracking','FilterEnvAmount':'Env Amount','FilterVelocity':'Velocity','ModWheelDest':'Wheel Dest','ArpRangeSens':'Arp Morph','O2PitchFine':'Fine','O2Pitch':'Pitch','bend_range':'Bend Range','PW':'Pulse Width','O1Waveform':'Osc 1','O2Waveform':'Osc 2','Auto':'Auto Glide','ModEnvLevel':'Amount','ModEnvDest':'Mod Dest','Lfo1Level':'Depth','Lfo1Waveform':'Wave','Lfo1Dest':'LFO 1 Dest','Lfo2Dest':'LFO 2 Dest'}
for k in ids:
 p=params[k];o=p.setdefault('options',[])
 p['lo']=p.get('min',0);p['hi']=p.get('max',len(o)-1)
 if o:p['default']=o.index(p['default'])
 if k in fields[:68]:
  idx,lo,hi,kind,off,de,mask,shift=map(int,re.search(r'\{"'+k+r'", ([^}]+)',hdr)[1].split(', '))
  p['default']=((raw[idx]>>shift)&mask if mask else raw[idx])-off
  if kind==5:p.update(lo=-128,hi=127)
  assert (p['lo'],p['hi'])==(lo-off,hi-off),(k,p,lo,hi)
 b=k.removesuffix('Sens')
 p['name']=short.get(k,short.get(b,params[b]['name'])).upper()
 if re.match('(Filter|Amp|Mod)Env[ADSR]$',b):p['name']=dict(A='ATTACK',D='DECAY',S='SUSTAIN',R='RELEASE')[b[-1]]
labels=['INIT','SAW LEAD','PULSE BASS','SOFT PAD','PLUCK','SYNC SWEEP','RING BELL','ACID']
presets=[[(params[k]['default']-params[k]['lo'])/(params[k]['hi']-params[k]['lo']) for k in ids]]
def key(k):
 return 'switch'+str(len(params[k]['options'])) if params[k]['options'] else 'knob'
# Stable parameter IDs keep master and synth automation on their original controls.
ids[:3]=['preset','gain','bank']
presets[0][:3]=[presets[0][1],presets[0][2],presets[0][0]]
if __name__=='__main__':
 with open('src/bank.rs','w') as f:
  print('const N:usize=80; static SPECS:[Spec;N]=[',file=f)
  for k in ids:
   p=params[k];print('Spec{key:"%s",name:"%s",lo:%d.,hi:%d.,options:&%s},'%(k,('M ' if k.endswith('Sens') else '')+p['name'],p['lo'],p['hi'],json.dumps(p['options'],ensure_ascii=False)),file=f)
  print('];static BANK:[[f64;N];1]=',presets,';static FIELDS:[i32;N]=',[fields.index(k) if k in fields else -1 for k in ids],';',file=f)
 Path('src/controls.h').write_text('static const char* keys[]={'+','.join(map(json.dumps,ids))+'};\n')
