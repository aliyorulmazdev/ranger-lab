"""Generate the original etched horizon masthead. No third-party art required."""
import random, math
from pathlib import Path
random.seed(431)
r=random.random
art=['''<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="320" viewBox="0 0 1600 320">
<defs>
<linearGradient id="sky" x2="0.1" y2="1"><stop stop-color="#425b63"/><stop offset=".58" stop-color="#b4b9a5"/><stop offset="1" stop-color="#e1c490"/></linearGradient>
<linearGradient id="fog" x2="0" y2="1"><stop stop-color="#c7cfc9" stop-opacity="0"/><stop offset="1" stop-color="#b2c3bf" stop-opacity=".5"/></linearGradient>
<radialGradient id="rim"><stop stop-color="#f3c994" stop-opacity=".78"/><stop offset="1" stop-color="#f0c792" stop-opacity="0"/></radialGradient>
<linearGradient id="shade"><stop stop-color="#111c20"/><stop offset=".28" stop-color="#111c20" stop-opacity=".94"/><stop offset=".56" stop-color="#122027" stop-opacity=".28"/><stop offset=".79" stop-color="#122027" stop-opacity="0"/><stop offset="1" stop-color="#0a1116" stop-opacity=".44"/></linearGradient>
<filter id="grain"><feTurbulence type="fractalNoise" baseFrequency=".65" numOctaves="3" stitchTiles="stitch"/></filter>
<path id="fir" d="M0 0L-2 18 -1 16 -5 29 -2 26 -8 40 -3 38 -11 55 -4 52 -15 70 -6 67 -17 82 -5 77 -21 94 -2 88 -2 100 2 100 2 88 20 92 7 78 18 83 5 63 13 70 4 50 10 55 3 35 8 42 2 25 5 30 1 15 2 18Z"/>
</defs><path fill="url(#sky)" d="M0 0H1600V320H0z"/>
<ellipse cx="1090" cy="149" rx="440" ry="270" fill="url(#rim)"/>
<circle cx="1080" cy="134" r="91" fill="#ffe4ae"/>
<g stroke="#ecd6a6" fill="none" opacity=".6"><circle cx="1080" cy="134" r="104"/><circle cx="1080" cy="134" r="109"/><circle cx="1080" cy="134" r="195" stroke-dasharray="1 6"/></g>''']
for i in range(55):
 x=600+r()*950;y=r()*160;w=r()*235
 art.append(f'<path fill="#fcdeb0" opacity="{r()*.09:.2f}" d="M{x:.0f} {y:.0f}q{w/2:.0f} {-r()*12:.0f} {w:.0f} 0l-83 1z"/>')
def ridge(points,col,trees=0):
 line=[]
 def split(a,b):
  x,y=a;u,v=b
  if u-x<4:line.append(a);return
  m=((x+u)/2,(y+v)/2+(r()-.5)*((u-x)**.7)*1.1)
  split(a,m);split(m,b)
 for a,b in zip(points,points[1:]):split(a,b)
 line.append(points[-1])
 art.append('<g fill="'+col+'"><path d="M0 330L'+' '.join(f'{x:.0f},{y:.0f}'for x,y in line)+'V330Z"/>')
 for x,y in line:
  if trees and r()>.43 and x>480:
   h=trees*(.12+r()**2)
   art.append(f'<use href="#fir" transform="translate({x:.0f} {y-h*.84:.0f}) scale({h/110:.2f})"/>')
  elif not trees and x>480:
   art.append(f'<path fill="#fff2ce" opacity="{r()*.16:.2f}" d="M{x:.0f},{y:.0f}l{r()*-60:.0f},{r()*64:.0f} 16,-9z"/>')
 art.append('</g>')
ridge([(0,60),(540,117),(720,45),(817,139),(909,100),(1050,209),(1270,110),(1370,148),(1450,42),(1600,90)],'#687c7b')
ridge([(0,80),(580,64),(831,172),(917,137),(1060,218),(1210,160),(1380,105),(1520,80),(1600,20)],'#445d60',18)
art.append('<path fill="url(#fog)" d="M0 128H1600V260H0Z"/>')
ridge([(0,0),(620,84),(760,190),(910,208),(1070,267),(1200,206),(1450,135),(1600,50)],'#354e50',36)
art.append('<path fill="url(#fog)" d="M0 196H1600V305H0Z"/>')
ridge([(0,12),(621,140),(811,228),(1030,310),(1140,250),(1300,240),(1600,97)],'#203336',56)
ridge([(0,0),(720,265),(970,335),(1160,291),(1200,247),(1270,241),(1330,257),(1600,158)],'#101c20',0)
for x,y,h in [(1540,57,207),(1483,97,178),(1422,146,120),(1580,24,218),(1390,190,89),(674,104,203),(740,160,122),(803,207,85)]:
 art.append(f'<use href="#fir" fill="#142428" transform="translate({x} {y}) scale({h/100})"/>')
art.append('''<g transform="translate(1238 246)" fill="#0c181b" stroke-linejoin="round">
<path d="M-10 1L-17 0 -7 -18 -6 -44 -11 -67 -16 -85 -10 -100 -4 -104 -10 -110 -6 -122 1 -125 9 -121 11 -110 6 -102 14 -95 19 -73 14 -78 10 -59 6 -41 14 -11 20 0 8 0 0 -29 -3 -45 -6 -16z"/>
<path d="M1 -104Q22 -102 40 -86L73 -78 42 -80 60 -71Q37 -76 27 -82Q51 -45 91 -40Q56 -34 40 -44L68 -18Q38 -28 25 -49L34 -17 10 -37 8 -77z"/>
<path d="M-12 -94L-20 -69 -30 -64 -29 -59 -14 -65 -6 -81z"/>
<g stroke="#0c181b" fill="none"><path d="M-17 -115Q-46 -97 -30 -63Q-21 -25 -41 -13L-45 -6" stroke-width="3"/><path d="M-17 -115L-22 -60 -45 -6M-48 -64L24 -59M-13 -75L34 -115M-5 -64L41 -109"/><path d="M26 -109L34 -115 29 -105M33 -102L41 -109 36 -99" stroke-width="3"/></g>
<path d="M-9 -110L-5 -121 2 -124 -3 -118 -9 -109M-11 -99L-15 -84 -10 -93 -5 -100" fill="#f3cd96"/></g>''')
for x,y,size in [(970,67,1),(987,61,.65),(934,98,.7),(1011,78,.45),(1040,103,.5),(943,80,.44),(963,96,.35),(1130,57,.55)]:
 art.append(f'<path transform="translate({x} {y}) scale({size})" fill="#283d42" d="M-12 -4Q-3 -4 0 0Q5 -6 13 -5Q3 -2 0 4Q-3 -1 -12 -4"/>')
art.append('<path fill="url(#shade)" d="M0 0H1600V320H0Z"/><path filter="url(#grain)" opacity=".085" d="M0 0H1600V320H0Z"/></svg>')
Path('web/public/horizon.svg').write_text('\n'.join(art),'utf8')
