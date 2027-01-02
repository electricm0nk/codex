# estimate: widths from the bundled Liberation Sans, heights from the look's own sizes
exec(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/p4count.py').read().split("caps={")[0])
from PIL import ImageFont
import textwrap
F='apps/desktop/src-tauri/resources/fonts/LiberationSans-Regular.ttf'
ft=ImageFont.truetype(F,900)
CM=2.54/72
def w(t,pt): return ft.getlength(t)/900*pt*CM
def sim(c,slots,cols,inset,paper,codes=' (V, S, M/DF)',maxbox=99,only=None):
    W,H={'letter':(21.59-3.2,27.94-3.6),'a4':(21.0-3.2,29.7-3.6)}[paper]
    l=cls('class:'+c); colw=(W-0.6*(cols-1))/cols
    line=9*CM*1.3; row0=max(0.34,9*CM*0.72)+2*inset
    tot=0;n=0;wrap=0
    for lv,s in enumerate(slots):
        if s is None: continue
        ks=[k for k in l if l[k]==lv and (only is None or book.get(k) in only)]
        b=min(s,maxbox); bw=b*0.34+(b-1)*2*CM+0.15
        tot+=0.7
        for k in ks:
            n+=1; ww=w(k+codes,9); lines=max(1,math.ceil(ww/(colw-bw-0.1)))
            wrap+=lines>1
            tot+=row0+(lines-1)*line
    return n,wrap,round(tot/cols/H,1)
d=[4,5,5,5,4,2,1]
for p in('letter','a4'):
  for cols in(2,3):
    for ins in (0.05,0.106):
      print(p,'cols',cols,'inset cm',ins,'spells, wrapped, pages',sim('druid',d,cols,ins,p), 'CRB only',sim('druid',d,cols,ins,p,only={'crb'}), 'CRB+APG',sim('druid',d,cols,ins,p,only={'crb','apg'}))
# today's look: names run together in 2 columns (if the list were fed in with no layout change)
l=cls('class:druid'); W=(18.39-.6)/2
import itertools
h=0
byl={lv:', '.join(k+' (V, S, M/DF)' for k in l if l[k]==lv) for lv in range(7)}
ls=[math.ceil(w(byl[i],9)/W) for i in range(7)]
print('run-in paragraphs, lines per level',ls,'pages',round(sum(max(ls[i:i+2]) for i in range(0,7,2))*9*CM*1.3/24.34,1))
# spellbook cards for the whole list
k=[x for x in l if l[x]<=6]; cw=(18.39-.4)/2-0.42
tl=sum(math.ceil(w(desc.get(x,''),8.5)/cw) for x in k)
print('spellbook text lines',tl,'field lines',9*len(k),'pages (2 columns)',round((tl*8.5*CM*1.37+len(k)*(9*8.5*CM*1.17+1.3))/2/24.34))
print('boxes',sum(s*sum(1 for x in l if l[x]==i) for i,s in enumerate(d)))
for s in('Cloak of Dreams','Insanity','Irresistible Dance'): print(s,l.get(s))
print('masked names levels 0-6',[x for x in k if x.startswith('Codex-Named')])
print('full 20',len(l), sim('druid',[4]*10,2,0.05,'letter'))
print('cleric 20',sim('cleric',[4]+[5]*9,2,0.05,'letter'))
