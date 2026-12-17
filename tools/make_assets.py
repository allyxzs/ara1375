#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#4ade80"; ACCENT2="#a3e635"; BG="#04120a"; VARIANT="vitrine"
CARDS=[('COLLECTIONS', '6'), ('MEAN SCORE', '62.1'), ('ON HOLD', '2')]; TITLE="ARA 1375 · Folklore Curator"; HERO="Legend showcase"; BIG="95.2"; LAB="SHOWCASE / VITRINE"
def font(size,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; base=hx(BG)
    img=Image.new("RGB",(W,H),base); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=tuple(min(255,int(base[i]+26*y/H)) for i in range(3)))
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(55,))
    d.ellipse([820,420,1360,900],fill=hx(ACCENT2)+(45,))
    d.rounded_rectangle([48,36,620,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),TITLE,font=font(26,True),fill=(245,250,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(10,10,10) if i==0 else (235,240,250))
    d.text((52,118),HERO,font=font(32,True),fill=(245,250,255))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    if VARIANT=="vitrine":
        for i in range(3):
            x=90+i*200; h=300+int(60*math.sin(i+t*3))
            d.rounded_rectangle([x,620-h,x+160,620],18,fill=(255,255,255,22),outline=hx(ACCENT)+(230,),width=3)
            d.ellipse([x+45,620-h+30,x+115,620-h+100],fill=hx(ACCENT2))
            d.line([(x-10,632),(x+170,632)],fill=hx(ACCENT),width=10)
    elif VARIANT=="trilha":
        pts=[(120+90*i,600-70*i+int(18*math.sin(t*6+i))) for i in range(7)]
        d.line(pts,fill=hx(ACCENT),width=8,joint="curve")
        for i,(x,y) in enumerate(pts):
            r=20+(10 if i==3 else 0); d.ellipse([x-r,y-r,x+r,y+r],fill=hx(ACCENT2) if i==3 else hx(ACCENT),outline=(255,255,255),width=3)
            d.ellipse([x-6,y-6,x+6,y+6],fill=(255,240,200))
    elif VARIANT=="gavetas":
        for i in range(4):
            y=220+i*112; off=int(26*t) if i==1 else 0
            d.rounded_rectangle([90+off,y,660,y+92],12,fill=(255,255,255,22),outline=(255,255,255,70),width=2)
            d.rounded_rectangle([300+off,y+36,450+off,y+56],10,fill=hx(ACCENT))
            d.text((120+off,y+28),f"FOLK-00{i+1}",font=font(24,True),fill=(245,240,230))
    else:
        pts=[(150,560),(300,340),(470,470),(590,260),(380,600),(560,580)]
        for i in range(len(pts)):
            for j in range(i+1,len(pts)):
                if (i+j)%2==0: d.line([pts[i],pts[j]],fill=hx(ACCENT)+(90,),width=2)
        for i,(x,y) in enumerate(pts):
            r=14+int(5*math.sin(t*6+i)); d.ellipse([x-r,y-r,x+r,y+r],fill=hx(ACCENT),outline=(255,255,255),width=2)
            d.text((x-8,y-34),"✦",font=font(26,True),fill=hx(ACCENT2))
    d.text((90,640),BIG,font=font(44,True),fill=(255,255,255))
    d.text((300,656),LAB,font=font(22,True),fill=hx(ACCENT))
    for i,(lab,val) in enumerate(CARDS):
        y=180+i*132; d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT)); d.text((762,y+48),val,font=font(38,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
