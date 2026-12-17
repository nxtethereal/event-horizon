# Draws the app icon with the same model the app uses for its black hole, so the two match.
import numpy as np
from PIL import Image
import os
ASSETS=os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),'assets')
DISC=np.array([214,229,255],float); HALO=np.array([70,130,255],float); TILE=np.array([8,10,13],float)

def render(px, R=0.29, ring=0.035, ss=4, boost=1.0):
    n=px*ss
    ys,xs=np.mgrid[0:n,0:n]
    x=(xs+0.5)/n*2-1; y=(ys+0.5)/n*2-1 + 0.02
    r=np.hypot(x,y); a=np.arctan2(y,x)
    light=np.zeros((n,n,3))
    def add(v,col): light[...] += np.clip(v,0,None)[...,None]*col
    # halo
    u=np.clip((r-0.9*R)/(2.7*R),0,1); add(0.20*(1-u)**2.2*(r>0.9*R),HALO)
    # the disc: an ellipse band
    squash=0.23; inner,outer=1.28*R,3.3*R
    re=np.hypot(x,y/squash); ae=np.arctan2(y/squash,x)
    ud=(re-inner)/(outer-inner); inband=(ud>=0)&(ud<=1); udc=np.clip(ud,0,1)
    disc=np.minimum(udc*9,1)*(1-udc)**1.25*(1-0.42*np.cos(ae))*0.9*1.5*inband*boost
    far=disc*(y<0); near=disc*(y>=0)
    add(far,DISC)
    # light bent round the hole
    ul=(r-0.985*R)/(0.965*R); inl=(ul>=0)&(ul<=1); ulc=np.clip(ul,0,1); s=np.sin(a)
    lobe=np.where(s<0,0.45+0.85*np.abs(s)**0.55,0.30+0.45*np.abs(s)**0.8)
    add(lobe*np.minimum(ulc*12,1)*(1-ulc)**2.1*(1-0.30*np.cos(a))*1.0*inl*boost,DISC)
    # the shadow hides what is behind it
    light[r<R]=0
    # photon ring, then the near half of the disc in front
    add(0.95*np.exp(-((r-R*1.005)/(ring*R))**2),DISC)
    add(near,DISC)
    rgb=np.clip(TILE+light*255/255.0,0,255)
    # rounded-square tile, anti-aliased
    rad=0.44; d=np.maximum(np.abs(x),np.abs(y-0.02))
    q=np.hypot(np.maximum(np.abs(x)-(1-rad),0),np.maximum(np.abs(y-0.02)-(1-rad),0))
    inside=np.where((np.abs(x)>1-rad)&(np.abs(y-0.02)>1-rad), q<=rad, d<=1.0)
    alpha=inside.astype(float)*255
    img=np.dstack([rgb,alpha]).astype(np.uint8)
    return Image.fromarray(img,'RGBA').resize((px,px),Image.LANCZOS)

big=render(256)
big.save(ASSETS+'/icon-256.png')
open(ASSETS+'/icon-256.rgba','wb').write(big.tobytes())
# small sizes get a larger hole and a thicker ring so they still read on the taskbar
sizes={256:big,128:render(128),64:render(64,R=0.30,ring=0.05),48:render(48,R=0.31,ring=0.06,boost=1.1),32:render(32,R=0.33,ring=0.08,boost=1.25),24:render(24,R=0.34,ring=0.10,boost=1.35),16:render(16,R=0.35,ring=0.12,boost=1.5)}
big.save(ASSETS+'/app.ico',format='ICO',sizes=[(s,s) for s in sizes],append_images=[sizes[s] for s in sizes if s!=256])
sheet=Image.new('RGBA',(256+128+64+48+32+24+16+70,256),(40,44,52,255)); xo=0
for s in [256,128,64,48,32,24,16]: sheet.paste(sizes[s],(xo,(256-s)//2),sizes[s]); xo+=s+10
sheet.save('/tmp/icon-sheet.png'); print('ok')
