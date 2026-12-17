"""NODALRED2X front panel in Maschine+ coordinates. Render at 3x for dial ticks and legends."""
from params import *
from PIL import Image,ImageDraw,ImageFont,ImageFilter
from math import sin,cos,radians
import random,subprocess
from functools import lru_cache
S=3
D=Path('panel/NodalRed2x');D.mkdir(exist_ok=True,parents=True)
screens=Path('screens');screens.mkdir(exist_ok=True)
ink='#19191c'
silver='#c5c6c8'
def xy(*v):return tuple(round(i*S) for i in v)
def rect(d,x,y,w,h,c,r=0):d.rounded_rectangle(xy(x,y,x+w,y+h),round(S*r),fill=c)
def line(d,x,y,u,v,c,w=1):d.line(xy(x,y,u,v),fill=c,width=round(S*w))
def disk(d,x,y,r,c):d.ellipse(xy(x-r,y-r,x+r,y+r),fill=c)
def grey(n):return (n,n,n+2)
@lru_cache(None)
def font(n):return ImageFont.truetype('artwork/Jost-600-Semi.ttf',int(n*S))
def text(d,x,y,t,n=15,c=ink,w=110,anchor='mm'):
 while font(n).getlength(t)>w*S:n-=.25
 d.text(xy(x,y),t,font=font(n),anchor=anchor,fill=c)
def led(d,x,y,on):
 disk(d,x,y,6,'#717171');disk(d,x,y-.5,5.5,'#161417')
 disk(d,x,y,4.6,'#ac1000' if on else '#421a19')
 disk(d,x,y,3.8,'#ff330e' if on else '#65191a')
 disk(d,x,y,2.4,'#ffad79' if on else '#551718')
 disk(d,x-1,y-1,1.3,'#fff6df' if on else '#ac6254')
def screw(d,x,y):
 disk(d,x,y,5,'#57565a');disk(d,x,y-.5,4,'#202124')
 line(d,x-2,y+2,x+2,y-2,'#848284',1.2)
cream='#fff9f3'
orange='#ff7467'
def paint(im):
 d=ImageDraw.Draw(im)
 d.rectangle((0,0,*im.size),fill='#b81729')
 rect(d,6,33,468,199,'#711522',5)
 rect(d,6,32,468,198,'#35353d',5)
 for x in (13,467):screw(d,x,16)
strip=Image.open('upstream/skin/n2xTrancy/knob_big.png').convert('RGBA')
def frame(kind,k):
 im=Image.new('RGBA',xy(110,124));d=ImageDraw.Draw(im)
 if kind=='knob':
  for j in range(25):
   a=radians(-145+j*290/24)
   def mark(r):return 55+sin(a)*r,59-cos(a)*r
   line(d,*mark(40),*mark(50 if j%3==0 else 45),'#d0bada',2 if j%3==0 else 1)
  y=round(k*127/63)*113
  im.alpha_composite(strip.crop((0,y,113,y+113)).resize(xy(87,87)),xy(12,16))
  text(d,18,104,'−',17,cream);text(d,92,104,'+',16,cream)
 else:
  n=int(kind[6:])
  active=round(k*(n-1)/63)
  for i in range(n):
   x=55+(i-(n-1)/2)*min(21,88/(n-1));y=34
   disk(d,x,y,5,'#141418');disk(d,x,y,3.8,'#beff65' if i==active else '#53604a')
   disk(d,x-1,y-1,1.4,'#ffffdb' if i==active else '#818576')
  rect(d,23,55,64,43,'#16161a',5);rect(d,25,55,60,37,'#78787a',4)
  rect(d,26,57,58,35,'#252328',4);rect(d,28,58,54,30,'#424246',3)
  line(d,31,59,79,59,'#68666c')
  text(d,55,73,('ON' if active else 'OFF') if n==2 else 'STEP',11,'#e1dce0')
 return im.resize((110,124),Image.Resampling.LANCZOS)
strips={}
for kind in sorted(set(map(key,ids))):
 a=Image.new('RGBA',(110,124*64))
 for k in range(64):a.paste(frame(kind,k),(0,k*124))
 a.save(D/(kind+'.png'));strips[kind]=a
heads=['VOICE MODE','PERFORMANCE','OSCILLATOR 2','ENVELOPE  /  DRIVE','AMPLIFIER','AMP  /  LFO 1','LFO 2  /  ARPEGGIATOR','FM  /  FILTER','AMP ENVELOPE','MOD  /  LFO']
left=['PROGRAM','BEND  /  WHEEL','OSCILLATOR 1','FILTER','FILTER ENVELOPE','MOD ENVELOPE','LFO 1','OSCILLATORS','FILTER ENVELOPE','GLIDE  /  MOD']
for pg,(title,row) in enumerate(pages):
 preview=Image.new('RGB',(960,237))
 for side in range(2):
  im=Image.new('RGB',xy(480,237));paint(im);d=ImageDraw.Draw(im)
  text(d,29,16,'NODALRED2X' if not side else title,22,cream,186,'lm')
  if not side:text(d,451,16,'CREATIVECAVE',12,cream,150,'rm')
  else:
   for j in range(10):rect(d,307+15*j,14,10,5,'#baff73' if pg==j else '#740f20',1)
  rect(d,8,33,464,22,'#4e4c59',3)
  text(d,240,44,heads[pg] if side else left[pg],14,cream,430)
  for i in range(4):
   x=60+120*i;pid=row[i+4*side]
   text(d,x,66,params[pid]['name'],14,cream,103)
   rect(d,x-51,199,102,30,'#605e5c',2);rect(d,x-50,200,100,28,'#211f20',2)
  img=im.resize((480,237),Image.Resampling.LANCZOS)
  img.save(D/f'nodalred2xp{pg+1}-{"right" if side else "left"}.png')
  for i in range(4):
   j=i+4*side;pid=row[j];p=params[pid];v=(p['default']-p['lo'])/(p['hi']-p['lo']);k=round(v*63)
   a=strips[key(pid)].crop((0,124*k,110,124*(k+1)))
   img.paste(a,(5+120*i,73),a)
   val='STARTERS' if pid=='bank' else labels[0] if pid=='preset' else p['options'][round(v*(len(p['options'])-1))] if p['options'] else str(p['default'])
   t=Image.new('RGBA',xy(100,26));text(ImageDraw.Draw(t),50,13,val,16,orange,98);t=t.resize((100,26))
   img.paste(t,(10+i*120,201),t)
  preview.paste(img,(480*side,0))
 preview.save(screens/f'preview-{pg+1}.png')
im=Image.new('RGB',xy(480,237));paint(im);d=ImageDraw.Draw(im)
text(d,22,18,'NODALRED2X',18,cream,104,'lm')
rect(d,10,40,460,191,'#1c1c20',4);rect(d,14,122,452,27,'#ac182b',2)
im.resize((480,237)).save(D/'picker.png')
def mag(*args):subprocess.run(['magick',*args],check=True)
wide=D/'MST_wide_v3.png'
mag('artwork/NODALRED2X.png','-trim','+repage','-resize','352x112','-gravity','center','-background','#282828','-extent','480x172+0-8','-alpha','remove','-alpha','off','-strip','PNG24:'+str(wide))
mag(wide,'-resize','240x','-background','#282828','-gravity','center','-extent','240x196','-strip',D/'MST_logo.png')
for keyname,dims in [('plugin','127x70'),('artwork','134x66')]:
 mag(screens/'preview-1.png','-crop','480x237+0+0','+repage','-resize',dims,'-gravity','center','-background','#202124','-extent',dims,'-strip',D/('MST_'+keyname+'_v2.png'))
mag(D/'MST_plugin_v2.png','-gravity','center','-background','#161719','-extent','151x172',wide,'+append',screens/'overview.png')

# Illustrate the two touch overlays at the same size as the PLAY preview.
def numbered(first, names):
 return [f'{i:02}   {name}' for i,name in enumerate(names,first)]
for control,title,rows in [
 ('bank','BANK    /    4 OF 14',numbered(1,['STARTERS','NL2 Factory','Card 1 B1','Card 1 B2','Card 1 B3','Card 2 B1','Card 2 B2'])),
 ('starter','STARTERS    /    4 OF 8',numbered(1,labels[:7])),
 ('factory','NL2 Factory    /    4 OF 40',numbered(1,['Sawbrass', 'Velocity strings', 'Resonance pad', 'Hard string pad', 'Resonance fade pad', 'Portamento quints', 'A fifth pad'])),
 ('preset','Card 1 B2    /    84 OF 99',numbered(81,['Poly Dark Saw/Tri Fast', 'Mono Dark Pulse Fade', 'FM Tri Short', 'Sync Res Tri Pad', 'Unison BP Noise Fade', 'Glide Noise Swell', 'Unison HP Noise Fast']))]:
 picker=Image.open(D/'picker.png').resize(xy(480,237))
 draw=ImageDraw.Draw(picker)
 text(draw,307,20,title,17,cream,327)
 for i,label in enumerate(rows):
  text(draw,240,58+26*i,label,19 if i==3 else 17,cream,430)
 picker.resize((480,237),Image.Resampling.LANCZOS).save(screens/f'{control}-list.png')
