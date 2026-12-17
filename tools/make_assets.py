#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1199 (PIL only, offline)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
RB = ["#f43f5e","#fb923c","#facc15","#a3e635","#34d399","#22d3ee","#38bdf8","#818cf8","#c084fc","#f472b6"]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
THEMES = ["Sleep","Eating","Movement","Mental","Anxiety","Breathing","Posture","Vision","Hearing","Oral",
          "Older","Children","Pregnancy","Caregivers","Access","Neurodiv.","Grief","Loneliness","Relations","First Aid"]
def frame(t=0.0):
    W,H = 1200,750
    img = Image.new("RGB",(W,H),(11,7,20)); d = ImageDraw.Draw(img,"RGBA")
    for i,c in enumerate(RB):  # rainbow arc bar
        d.rectangle([48+i*110,36,48+(i+1)*110,52],fill=hx(c)+(235,))
    d.rounded_rectangle([48,72,620,128],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((74,86),"ARA 1199 · People Supreme Central",font=font(25,True),fill=(250,245,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,72,x+60,128],28,fill=hx(RB[8]) if i==0 else (255,255,255,20))
        d.text((x+15,88),lab,font=font(20,True),fill=(255,255,255) if i==0 else (237,233,254))
    d.text((52,148),"99 agents · 20 themes · one rainbow hub",font=font(32,True),fill=(250,245,255))
    # KPI cards
    for i,(lab,val) in enumerate([("ENTRIES","100"),("THEMES","20"),("ROLES","5+1"),("SHOWN","100")]):
        x=48+i*282
        d.rounded_rectangle([x,205,x+262,320],28,fill=(255,255,255,16),outline=hx(RB[i*2])+(200,),width=3)
        d.text((x+24,222),lab,font=font(18,True),fill=hx(RB[i*2]))
        d.text((x+24,250),val,font=font(52,True),fill=(255,255,255))
    # theme chips grid (hero)
    shown = int(6 + t*14)
    for i,name in enumerate(THEMES[:shown]):
        x=48+(i%5)*222; y=355+(i//5)*88
        c=hx(RB[i%10])
        d.rounded_rectangle([x,y,x+205,y+70],22,fill=(255,255,255,14),outline=c+(220,),width=3)
        d.ellipse([x+16,y+22,x+42,y+48],fill=c)
        d.text((x+54,y+14),name,font=font(20,True),fill=(250,245,255))
        d.text((x+54,y+40),f"ara{1100+i*5}",font=font(16),fill=(196,181,253))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
