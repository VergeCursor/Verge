"""Render the site hero and 15 second Instagram pilot. Run from public on Windows."""
import math
import sys
import subprocess
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

site = Path("site")
@lru_cache(None)
def font(size, bold=True):
    path = Path("iPad USB/fonts") / ("Flaviotte.ttf" if bold else "Shippori-Reader.ttf")
    return ImageFont.truetype(str(path), size)

def label(d, xy, s, size, color=255, bold=True):
    face = font(size, bold)
    if face.getlength(s)>948:
        face=font(int(size*948/face.getlength(s)),bold)
    left,top,right,bottom=face.getbbox(s)
    d.text((xy[0]-(left+right)/2,xy[1]-(top+bottom)/2),s,fill=color,font=face)

def hardware(empty_note=False):
    # A single continuous landscape of folded paper across the two screens.
    im=Image.new("L",(2400,840))
    d=ImageDraw.Draw(im)
    y,x=np.mgrid[:840,:2400]
    z=14+24*np.exp(-((x-1750)/510)**2-y/300)
    for i in range(8):
        a=0.0031*x+i*.39
        ridge=296+i*71+151*np.cos(a)+36*np.sin(a*2-.6)
        dist=y-ridge
        light=(.5+.5*np.cos(a-2.5))**2
        z=np.where(dist>=0,8+(48+180*light)*np.exp(-dist/(55+i*4))+24*np.exp(-dist/3),z)
    wallpaper=Image.fromarray(np.clip(z,0,255).astype('uint8'))
    for left,top,right,bot,r,b in [(112,27,1332,790,30,19),(1470,133,2320,790,54,34)]:
        for j,c in enumerate([85,210,230,134,71,42,21,8]):
            d.rounded_rectangle((left+j,top+j,right-j,bot-j),r-j,c)
        rect=(left+b,top+b,right-b,bot-b)
        mask=Image.new("L",im.size)
        ImageDraw.Draw(mask).rounded_rectangle(rect,r-b,255)
        im.paste(wallpaper,mask=mask)
        cx=(left+right)//2
        cy=top+b//2+2
        d.ellipse((cx-4,cy-4,cx+4,cy+4),38)
        d.ellipse((cx-1,cy-2,cx+1,cy),96)
    for j in range(26):
        w=int(42*(j/26)**3)
        c=int(140+56*math.cos(j*.12)+38*math.sin(j*.3))
        d.line((26+w,787+j,1416-w,787+j),c)
    d.rounded_rectangle((620,785,822,794),5,88)
    d.rounded_rectangle((1770,737,2020,743),3,211)
    # Independent iPad Notes view with a compact library and editor.
    d.rounded_rectangle((1504,167,2286,756),20,13)
    def text(x,y,string,size,c=238):
        d.text((x,y),string,font=font(size,False),fill=c,anchor="lt")
    def line(points,c=214,w=3):
        d.line(points,c,w,joint="curve")
    text(1532,183,"9:41",17)
    text(1586,183,"Sat Jun 12",17)
    for r in (12,8,4):
        d.arc((2156-r,200-r,2156+r,200+r),220,320,222,3)
    text(2180,183,"100%",17)
    d.rounded_rectangle((2231,185,2259,198),4,outline=201,width=2)
    d.rectangle((2235,189,2255,194),242)
    d.rounded_rectangle((1516,214,1754,723),22,32)
    d.rounded_rectangle((1538,235,1569,259),5,outline=222,width=2)
    line([(1548,236),(1548,258)],220,2)
    text(1538,290,"Notes",33)
    d.rounded_rectangle((1531,346,1740,387),18,49)
    d.ellipse((1547,357,1562,372),outline=168,width=2)
    line([(1560,370),(1566,376)],168,2)
    text(1576,356,"Search",18,164)
    text(1539,411,"Today",18,182)
    for j,(title,detail) in enumerate([("Dinner plans","8:00 PM"),("Weekend","Packing list"),("Ideas","Sketchbook")]):
        y=449+j*87
        if not j: d.rounded_rectangle((1527,y-9,1743,y+66),13,67)
        text(1540,y+3,title,21)
        text(1540,y+34,detail,16,175)
    # Inline compose, share and more controls.
    d.rounded_rectangle((1788,234,1814,260),5,outline=215,width=2)
    line([(1800,249),(1818,230)],237,4)
    line([(2155,243),(2155,259),(2181,259),(2181,243)],220,2)
    line([(2168,249),(2168,227)],222,2)
    line([(2160,236),(2168,227),(2176,236)],222,2)
    d.ellipse((2212,230,2245,263),outline=209,width=2)
    for x in (2220,2228,2236): d.ellipse((x-2,245,x+2,249),222)
    label(d,(2020,305),"June 12 at 9:41 AM",17,143,False)
    text(1795,351,"Dinner plans",45)
    if not empty_note:
        text(1797,427,"See you at 8.",30,221)
    for i,item in enumerate(["Reserve a table","Pick up flowers"]):
        y=511+i*58
        d.ellipse((1797,y,1827,y+30),fill=219 if not i else None,outline=178,width=2)
        if not i: line([(1804,y+15),(1810,y+21),(1821,y+9)],28,3)
        text(1845,y+2,item,24,162 if not i else 231)
    d.rounded_rectangle((1785,735,2005,741),3,211)
    return im

def ease(t,a,b):
    v=min(1,max(0,(t-a)/(b-a)))
    return v*v*(3-2*v)

def cursor(d,x,y,s):
    pts=[(x+i*s,y+j*s) for i,j in [(0,0),(3,87),(24,67),(42,105),(59,96),(41,59),(71,59),(0,0)]]
    d.polygon(pts,255)
    d.line(pts,0,max(1,int(4*s)),joint="curve")

def ipad_cursor(im,x,y,scale):
    # Supersample a soft, translucent arrow with no stem.
    size=max(1,round(70*scale))
    mask=Image.new("L",(280,280))
    pen=ImageDraw.Draw(mask)
    points=[(20,24),(232,166),(132,178),(52,258)]
    pen.polygon(points,204)
    pen.line(points+[points[0]],204,19,joint="curve")
    mask=mask.resize((size,size),Image.Resampling.LANCZOS)
    im.paste(255,(round(x),round(y),round(x)+size,round(y)+size),mask)

def headphones(d,x,y,t):
    d.arc((x-210,y-218,x+210,y+202),180,360,255,23)
    for j in [-1,1]:
        cx=x+j*178
        d.rounded_rectangle((cx-45,y-42,cx+45,y+116),43,238)
    for i in range(-5,6):
        h=int(12+52*abs(math.sin(t*6+i*.68))*math.exp(-.045*i*i))
        cx=x+i*19
        d.rounded_rectangle((cx-5,y-h+25,cx+5,y+h+25),5,245)

def frame(t):
    im=Image.new("L",(1080,1920))
    d=ImageDraw.Draw(im)
    if t<3.94:
        f=ease(t,.56,2.94)
        scale=1.03-.17*ease(t,1,2.8)
        x=680+1420*f
        y=475-144*math.sin(f*math.pi)
        ox=round(540-(720+1170*ease(t,.82,3.08))*scale)
        oy=round(1000-420*scale)
        im.paste(devices.resize((round(2400*scale),round(840*scale)),Image.Resampling.LANCZOS),(ox,oy))
        a=1-ease(t,1.49,1.79) if t<1.8 else ease(t,1.81,2.08)
        label(d,(540,412+round(35*(1-a))),"Windows." if t<1.8 else "iPadOS.",162,int(a*255))
        px=ox+x*scale
        py=oy+y*scale
        label(d,(540,1512),"Control native iPad apps.",53,int(255*ease(t,1.82,2.2)),False)
        if x<1393:
            cursor(d,px,py,.51)
        else:
            ipad_cursor(im,px,py,.44)
    elif t<7.0:
        paste=t>=5.44
        im.paste(255,(0,0,1080,1920))
        label(d,(540,510),"Paste." if paste else "Copy.",205,0)
        label(d,(540,698),"in iPad Notes" if paste else "on Windows",60,85,False)
        w=round(662*(1 if paste and t>=6.24 else 0 if paste else ease(t,4,4.69)))
        if not paste:
            d.rectangle((209,900,209+w,1034),0)
        if w or not paste:
            label(d,(540,962),"See you at 8.",86,0,False)
            if not paste:
                layer=Image.new("L",im.size)
                label(ImageDraw.Draw(layer),(540,962),"See you at 8.",86,255,False)
                im.paste(layer.crop((209,900,209+w,1034)),(209,900))
        if paste:
            x=240+round(w*.91)
            if t<6.58 or t>6.96:
                d.line((x,908,x,1020),0,6)
        else:
            cursor(d,210+w,1030,.38)
        for i,k in enumerate(["Ctrl","V" if paste else "C"]):
            p=ease(t,6.10 if paste else 4.78,6.24 if paste else 4.92)-ease(t,6.45 if paste else 5.1,6.68 if paste else 5.33)
            x=[372,564][i]
            y=1260+int(p*9)
            d.rounded_rectangle((x,y,x+[169,130][i],y+124),24,255-int(p*255),0,4)
            label(d,(x+[84,65][i],y+58),k,45,255 if p>.5 else 0,False)
    elif t<11.74:
        label(d,(540,438),"Windows + iPad",110)
        label(d,(540,576),"One pair of headphones.",69,198,False)
        headphones(d,540,990+round(60*(1-ease(t,7,7.45))),t)
        label(d,(540,1360),"Audio sharing over USB",52,int(216*ease(t,8.75,9.22)),False)
    else:
        p=ease(t,11.74,12.12)
        im.paste(logo,(190,round(330+(1-p)*42)),Image.new("L",logo.size,round(p*255)))
        label(d,(540,1002),"Verge Cursor",124,int(255*ease(t,11.94,12.35)))
        label(d,(540,1160),"Free & open source",58,int(255*ease(t,12.36,12.68)),False)
        label(d,(540,1280),"Cross the verge.",46,int(193*ease(t,13.19,13.54)),False)
    return im

logo=Image.open(site/"VergeLogo.png").convert("L").resize((700,700), Image.Resampling.LANCZOS)
headline="Cross the verge."
face=font(320)
left,top,right,bottom=face.getbbox(headline)
art=Image.new("L",(right-left+8,bottom-top+8))
ImageDraw.Draw(art).text((4-left,4-top),headline,font=face,fill=255)
art.save(site/"headline.png",optimize=True)
devices=hardware()
devices.save(site/"devices.png",optimize=True)
if len(sys.argv)>1:
    devices=hardware(empty_note=True)
    fps=30
    pipe=subprocess.Popen(["ffmpeg","-loglevel","error","-y","-f","rawvideo","-pix_fmt","gray","-s","1080x1920","-r",str(fps),"-i","-", "-i",sys.argv[1],"-c:v","libx264","-threads","4","-preset","veryfast","-crf","16","-pix_fmt","yuv420p","-af","loudnorm=I=-16:TP=-1.5:LRA=8","-ar","48000","-c:a","aac","-b:a","160k","-movflags","+faststart",str(site/"pilot.mp4")],stdin=subprocess.PIPE)
    for n in range(fps*15):
        pipe.stdin.write(frame(n/fps).tobytes())
    pipe.stdin.close()
    sys.exit(pipe.wait())
