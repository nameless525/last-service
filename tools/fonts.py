"""Bake the fixed glyph repertoire for the station and interface on macOS."""
from PIL import Image, ImageDraw, ImageFont
from pathlib import Path
import unicodedata as ud
root=Path('/System/Library/Fonts')
s=root/'Supplemental'
ja=next(p for p in root.glob('*.ttc') if '角ゴシック W6' in ud.normalize('NFC',p.name))
spec=[(s/'DIN Condensed Bold.ttf',0),(root/'Avenir Next.ttc',2),(s/'Baskerville.ttc',0),(ja,0)]
jp=''.join(dict.fromkeys("月白駅南口改札乗車券精算機出口入口切符新宿渋谷行各停急快線夜最終番発次電上野東西中止運転見合せ自動販売冷温珈琲水茶新聞時刻表夜行喫茶月光ラーメン餃子居酒屋赤花薬局営業中カラオケホテル電気食堂東京牛丼焼鳥本店寿司立入禁止東京消防庁救急無線空車夜行駅前立入禁止止まれ終点出口都営バス徐行最終列車非常事態危険終電特発災害避難高架下保守鉄道路信号北側回送閉鎖受付注意空港方面工事進物案内所放題開通番線先着駅員両別館用改正点検日病院区快速終着線救護市地下郵便交番連絡始ご案内時分発番線階駐車場夜明け雨病棟点灯出口到着再生扉定刻朝明新宿桜・↑↓←→霞彼岸神社銀総医療黒製鋼星海遊園地"))
assert len(jp)<=224,len(jp)
print(len(jp))
Path('assets/fonts/jp.txt').write_text(jp)
sz=112
atlas=Image.new('L',(sz*32,sz*16))
for i,(path,idx) in enumerate(spec):
    f=ImageFont.truetype(str(path),120,index=idx)
    if i==1:
        f=ImageFont.truetype(str(path),96,index=idx)
        metrics=bytes(round(f.getlength(chr(c))) for c in range(32,127))
        Path('assets/fonts/advance.bin').write_bytes(metrics)
    print(f.getname())
    for j,ch in enumerate(jp if i==3 else map(chr,range(32,127))):
        if ch==' ': continue
        if i == 1:
            n=i*96+j
            ImageDraw.Draw(atlas).text((n%32*sz+56,n//32*sz+81),ch,255,font=f,anchor='ms')
            continue
        l,t,r,b=f.getbbox(ch)
        glyph=Image.new('L',(r-l,b-t))
        ImageDraw.Draw(glyph).text((-l,-t),ch,255,font=f)
        n=i*96+j
        h=96 if ch.isupper() or ch.isdigit() or not ch.isascii() else min(96,int((b-t)*96/(f.getbbox('H')[3]-f.getbbox('H')[1])))
        w=min(102,int((r-l)*h/(b-t)/[.54,.66,.72,1][i]))
        glyph=glyph.resize((max(1,w),max(1,h)),Image.Resampling.LANCZOS)
        offset=8 if ch!='.' and ch!=',' and ch!='_' and ch.isupper() else sz-h-8
        if ch in "-+=:*~": offset=(sz-h)//2
        atlas.paste(glyph,(n%32*sz+(sz-w)//2,n//32*sz+offset))
atlas.save('assets/fonts/type.png')
