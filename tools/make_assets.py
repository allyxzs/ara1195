#!/usr/bin/env python3
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#7c6cff";BG="#0b1026"
def font(s):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(t):
    im=Image.new("RGB",(1200,750),BG);d=ImageDraw.Draw(im,"RGBA")
    for i in range(6): d.ellipse([-200+i*40,-260+i*30,700,300],fill=ACC+"22")
    d.rounded_rectangle([50,45,1150,705],28,fill=(255,255,255,14),outline=ACC,width=2)
    d.rounded_rectangle([80,75,150,145],16,fill=ACC);d.rectangle([108,88,122,132],fill=BG);d.rectangle([93,103,137,117],fill=BG)
    d.text((175,82),"ARA 1195 — First Aid Companion",font=font(40),fill="white")
    d.text((175,132),"first-aid kit readiness: quantities, minimums and expiry dates",font=font(21),fill=(220,220,230))
    d.rounded_rectangle([80,180,1120,235],14,fill=(127,29,29,235))
    d.text((100,196),"NOT a substitute for emergency services — call your local emergency number.",font=font(22),fill="white")
    vals=[82,64,95,48,76,88]
    for i,v in enumerate(vals):
        x=80+i*175;d.rounded_rectangle([x,275,x+150,430],20,fill=(255,255,255,16))
        d.text((x+18,295),str(int(v*t))+"%",font=font(42),fill=ACC)
        d.rounded_rectangle([x+18,375,x+132,392],8,fill=(255,255,255,40))
        d.rounded_rectangle([x+18,375,x+18+int(114*v*t/100),392],8,fill=ACC)
    for i in range(4):
        y=475+i*52;d.text((90,y),["EN","PT","ES","127.0.0.1:11950"][i],font=font(24),fill="white")
        d.rounded_rectangle([260,y+4,260+int(760*t*(0.5+i*0.13)),y+22],9,fill=ACC)
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(0.25+0.15*i) for i in range(6)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=260,loop=0)
print("assets ok")
