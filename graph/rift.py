"""Rift Station: a local first-person Studio experience. No external game runtime."""
import math as m
import time
import array
import subprocess
import shutil
import os
import terminal

MAP = (
    '###################',
    '#>....r...#...+..X#',
    '#..##..##.#.##.##.#',
    '#..#...#..D..r..#.#',
    '#..#.c.#..#.###.#.#',
    '#..#####..#...#...#',
    '#....r....###.#.###',
    '##D####.###...#...#',
    '#....#..+...r...c.#',
    '#.##.#.####.###...#',
    '#..#...#..#...###D#',
    '##.###.#..###.....#',
    '#..r...D...r..#.#.#',
    '#.###..#..##..#.#.#',
    '#.c....#...+..#...#',
    '###################',
)
W,H=800,480


class Station:
    def __init__(self):
        self.grid=[list(row) for row in MAP]
        self.objects=[]
        self.x=self.y=1.5
        self.angle=self.cool=self.flash=self.hurt=self.clock=0.
        self.health=100
        self.charge=0
        self.phase='active'
        self.events=[]
        self.message='Find 3 cells and reach the green lift'
        self.until=4
        self.revision=0
        for y,row in enumerate(MAP):
            for x,t in enumerate(row):
                if t in 'rc+X':
                    self.objects.append(dict(id=f'unit-{x}-{y}',kind=t,x=x+.5,y=y+.5,hp=2,wait=.9))

    def tile(self,x,y):
        if not (0<=y<len(self.grid) and 0<=x<len(self.grid[0])):
            return '#'
        return self.grid[int(y)][int(x)]

    def ray(self,x,y,dx,dy):
        # Exact grid intersections. Camera rays have unit forward component.
        ix,iy=int(x),int(y)
        sx,sy=(1 if dx>0 else -1),(1 if dy>0 else -1)
        ax,ay=1/max(abs(dx),1e-12),1/max(abs(dy),1e-12)
        tx=(ix+1-x if dx>0 else x-ix)*ax
        ty=(iy+1-y if dy>0 else y-iy)*ay
        for _ in range(64):
            side=tx>=ty
            if side:
                iy+=sy;distance=ty;ty+=ay
            else:
                ix+=sx;distance=tx;tx+=ax
            tile=self.tile(ix,iy)
            if tile in '#D':
                return distance,ix,iy,side,(x+dx*distance if side else y+dy*distance)%1
        raise RuntimeError('unbounded level')

    def move(self,x,y,dx,dy):
        def clear(a,b):
            return all(self.tile(a+i,b+j) not in '#D' for i in (-.18,.18) for j in (-.18,.18))
        if clear(x+dx,y): x+=dx
        if clear(x,y+dy): y+=dy
        return x,y

    def relative(self,o):
        dx,dy=o['x']-self.x,o['y']-self.y
        c,s=m.cos(self.angle),m.sin(self.angle)
        return dx*c+dy*s,dy*c-dx*s

    def notify(self,text):
        self.message=text;self.until=self.clock+1.8

    def step(self,held,dt):
        if self.phase!='active':return
        dt=min(.05,max(0,dt));self.clock+=dt;self.revision+=1
        self.angle+=2.5*dt*(('right' in held)-('left' in held))
        c,s=m.cos(self.angle),m.sin(self.angle)
        f=int(bool(held&{'w','up'}))-int(bool(held&{'s','down'}))
        a=('d' in held)-('a' in held)
        speed=dt*(4.6 if held&{'shift_l','shift_r'} else 3)/max(1,m.hypot(f,a))
        self.x,self.y=self.move(self.x,self.y,(f*c-a*s)*speed,(f*s+a*c)*speed)
        self.cool=max(0,self.cool-dt);self.flash=max(0,self.flash-dt);self.hurt=max(0,self.hurt-dt)
        wall,x,y,_,_=self.ray(self.x,self.y,c,s)
        if 'e' in held and wall<1.55 and self.tile(x,y)=='D':
            self.grid[y][x]='.';self.events.append('door')
        if held&{'space','fire','control_l'} and not self.cool:
            self.flash=.08;self.cool=.21;self.events.append('shot')
            targets=[(z,o['id'],o) for o in self.objects for z,u in [self.relative(o)]
                     if o['kind']=='r' and 0<z<wall and abs(u)<.29]
            if targets:
                target=min(targets)[2];target['hp']-=1
                if not target['hp']:
                    self.objects.remove(target);self.events.append('burst')
        for o in self.objects[:]:
            dx,dy=self.x-o['x'],self.y-o['y'];d=m.hypot(dx,dy);kind=o['kind']
            if kind=='r':
                if d>8 or self.ray(o['x'],o['y'],dx,dy)[0]<1:continue
                o['wait']-=dt
                if d>.58:
                    o['x'],o['y']=self.move(o['x'],o['y'],dx*dt/d,dy*dt/d)
                elif o['wait']<=0:
                    o['wait']=.85;self.health=max(0,self.health-12);self.hurt=.19;self.events.append('hit')
                    if not self.health:self.phase='lost';return
            elif d<.68:
                if kind=='X':
                    if self.charge==3:self.phase='won';self.events.append('cell');return
                    self.notify('Lift offline · collect all three cells');continue
                if kind=='+':
                    if self.health==100:continue
                    self.health=min(100,self.health+35);self.notify('Hull restored')
                else:
                    self.charge+=1;self.notify('Lift powered' if self.charge==3 else 'Flux cell acquired')
                self.objects.remove(o);self.events.append('cell')

    def snapshot(self):
        nodes=[dict(id='pilot',kind='player',label='Pilot',state=self.phase)]
        edges=[]
        for o in self.objects:
            kind={'r':'drone','c':'cell','+':'repair','X':'lift'}[o['kind']]
            nodes.append(dict(id=o['id'],label=kind,kind=kind))
            dx,dy=o['x']-self.x,o['y']-self.y
            if self.ray(self.x,self.y,dx,dy)[0]>=1:
                edges.append(dict(source='pilot',target=o['id'],kind='line of sight'))
        return terminal.admit(dict(source='studio.rift',revision=self.revision,
            aperture=dict(id='station',scope='local-game',generation=1,stale=False,omittedNodes=0,omittedEdges=0),
            graph=dict(nodes=nodes,edges=edges)))


def draw(cv,g,show_map):
    cv.delete('all')
    def rect(x,y,w,h,color):cv.create_rectangle(x,y,x+w,y+h,fill=color,outline='')
    def text(x,y,label,size=12,color='#e6f8ff',anchor='center'):
        cv.create_text(x,y,text=label,fill=color,font=('monospace',size,'bold'),anchor=anchor)
    rect(0,0,W,H,'#101423')
    for i in range(24):
        v=15+i*2;rect(0,240+i*10,W,10,f'#{v:02x}{v+4:02x}{v+10:02x}')
    c,s=m.cos(g.angle),m.sin(g.angle);depth=[]
    for col in range(0,W,4):
        k=(col-398)/460
        d,x,y,side,u=g.ray(g.x,g.y,c-k*s,s+k*c);depth.append(d)
        h=min(4000,460/max(.01,d));top=240-h/2
        door=g.tile(x,y)=='D';v=int((106 if side else 143)/(1+.19*d))
        if u<.04 or u>.96:v//=2
        color=f'#{v:02x}{v//2:02x}19' if door else f'#{v//2:02x}{v:02x}{v+24:02x}'
        rect(col,top,4,h,color);rect(col,top+.82*h,4,.05*h,'#162539')
        if .14<u<.86:rect(col,top+.14*h,4,.035*h,'#ffb357' if door else '#6de5de')
        if door and int(u*12)%2:rect(col,top+.5*h,4,.08*h,'#201826')
    for o in sorted(g.objects,key=lambda v:g.relative(v)[0],reverse=True):
        z,u=g.relative(o)
        if z<.12:continue
        center=400+460*u/z;size=265/z;t=o['kind'];base=240+(.20*size if t in '+c' else 0)
        for col in range(max(0,int((center-size/2)/4)),min(200,int((center+size/2)/4)+1)):
            if depth[col]<z:continue
            q=abs((col*4-center)/size)
            if q>.5:continue
            def bar(y,h,color):rect(col*4,base+y*size,4,h*size,color)
            if t=='r':
                if q>.32:bar(-.15,.38,'#ffc16a');bar(-.35,.17,'#f05438')
                else:
                    bar(-.36+q*.48,.72-q*.96,'#bc3756' if o['hp']==2 else '#fb8052')
                    bar(-.12,.24,'#26132e')
                    if q<.18:bar(-.06,.12,'#fff2af')
            elif t=='X':
                bar(-.8,1.64,'#49ec9b' if q>.37 or g.charge==3 else '#175b54')
            elif t=='c' and q<.25:bar(-.36+q,.72-2*q,'#91faff' if q<.1 else '#10c6e5')
            elif t=='+' and q<.32:bar(-.3,.6,'#f6f8e2');bar(-.2 if q<.07 else -.06,.4 if q<.07 else .12,'#d43b59')
    if g.flash:cv.create_polygon(385,381,355,319,394,337,400,285,410,340,449,315,415,381,fill='#ffdc8d')
    for w,y,color in [(150,425,'#101325'),(92,390,'#35425b'),(58,363,'#1b243a'),(30,374,'#677593'),(12,389,'#73faff')]:
        rect(400-w/2,y+int(g.flash*130),w,140,color)
    for dx,dy in ((-10,0),(8,0),(0,-10),(0,8)):rect(400+dx,240+dy,3,3,'white')
    if g.hurt:cv.create_rectangle(5,5,795,475,outline='#ff4054',width=10)
    rect(0,480,800,58,'#0a111b');text(18,508,f'HULL {g.health:03}',16,'#ff967a','w')
    text(400,508,'R I F T   /   0 1',13);text(780,508,f'CELLS {g.charge}/3',16,'#67ede3','e')
    if g.clock<g.until:text(400,30,g.message)
    if show_map:
        rect(150,23,500,432,'#101626');snap=g.snapshot()
        for y,row in enumerate(g.grid):
            for x,t in enumerate(row):
                if t in '#D':rect(172+24*x,43+24*y,23,23,'#596882' if t=='#' else '#de8631')
        px,py=172+24*g.x,43+24*g.y
        visible={e['target'] for e in snap['graph']['edges']}
        for o in g.objects:
            x,y=172+24*o['x'],43+24*o['y']
            if o['id'] in visible:cv.create_line(px,py,x,y,fill='#466689')
            text(x,y,o['kind'].upper(),11,{'r':'#ff6788','c':'cyan','+':'white','X':'#62ea9d'}[o['kind']])
        cv.create_line(px,py,px+17*c,py+17*s,arrow='last',width=4,fill='#ffef8a')
        text(400,440,'C cell   R drone   + repair   X lift',10)
    if g.phase!='active':
        rect(134,175,532,128,'#0d1426');text(400,217,{'paused':'PAUSED','won':'STATION EVACUATED','lost':'HULL BREACHED'}[g.phase],22)
        text(400,266,'P to resume' if g.phase=='paused' else 'R to restart')


def play(smoke=False):
    import tkinter as tk
    root=tk.Tk();root.title('Ozma Studio  /  Rift Station')
    cv=tk.Canvas(root,width=W,height=538,highlightthickness=0);cv.pack()
    tk.Label(root,text='WASD move   ← → turn   Space fire   E door   Shift sprint   M map   P pause   R restart   Esc quit',
             bg='#0a111b',fg='#adcadf',pady=8).pack(fill='x')
    g=Station();held=set();last=time.monotonic();audio=None
    if not smoke and shutil.which('aplay'):
        audio=subprocess.Popen(['aplay','-q','-t','raw','-f','S16_LE','-r','22050'],stdin=subprocess.PIPE,stderr=subprocess.DEVNULL,bufsize=0)
        os.set_blocking(audio.stdin.fileno(),False)
    def key(e):
        nonlocal g
        k=e.keysym.lower()
        if k in held:return
        held.add(k)
        if k=='escape':root.destroy()
        if k=='r':g=Station()
        if k=='p' and g.phase in ('active','paused'):g.phase='paused' if g.phase=='active' else 'active'
    def blur(_):
        held.clear()
        if g.phase=='active':g.phase='paused'
    root.bind('<KeyPress>',key);root.bind('<KeyRelease>',lambda e:held.discard(e.keysym.lower()))
    root.bind('<FocusOut>',blur);cv.bind('<Button-1>',lambda _:held.add('fire'));cv.bind('<ButtonRelease-1>',lambda _:held.discard('fire'))
    def tick():
        nonlocal last
        now=time.monotonic();g.step(held,now-last);last=now
        draw(cv,g,'m' in held)
        if audio and audio.poll() is None:
            for event in g.events:
                freq={'cell':840,'door':230,'shot':410,'hit':110,'burst':170}[event]
                tone=array.array('h',(int(4800*(1-i/1600)*m.sin(i*freq*(1-i/4000)*m.tau/22050)) for i in range(1600)))
                try:audio.stdin.write(tone.tobytes());audio.stdin.flush()
                except BrokenPipeError:break
        g.events.clear();root.after(25,tick)
    try:
        tick()
        if smoke:
            root.update();assert len(cv.find_all())>200;root.destroy()
        else:root.mainloop()
    finally:
        if audio and audio.poll() is None:audio.terminate();audio.wait()
    return 0
