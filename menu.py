"""Local PengVIn translation. Only rustc sees the disposable overlay."""
import os, shutil, subprocess, sys, tempfile, time
from pathlib import Path
here=Path(__file__).resolve().parent
source=here.parent/'source'
def log(message):
    try:
        with (here/'menu-zh.log').open('a') as f:
            print(time.strftime('%F %T'),message,file=f)
    except OSError: pass
def achievements(tree,gui):
    path=tree/('gui/mod.rs' if gui else 'menu_overlay.rs')
    original=path.read_text()
    s=original
    def replace(a,b):
        nonlocal s
        if s.count(a)!=1: raise ValueError('unknown achievement layout: '+a[:30])
        s=s.replace(a,b)
    if gui:
        replace('            let item = pengvin_gui::AchievementItem {','''            let zh = self.ui.global::<Locale>().get_language().as_str() == "zh_CN";
            let (name,desc) = achievement_zh::text(&a.id,&a.name,&a.description,zh);
            let item = pengvin_gui::AchievementItem {''')
        replace('''                name: s(&a.name),
                description: s(if a.unlocked || !a.hidden || revealed {
                    &a.description
                } else {
                    &a.locked_description
                }),''','''                name: s(name),
                description: s(if a.unlocked || !a.hidden || revealed {
                    desc
                } else if zh {
                    "继续游戏以揭示此成就。"
                } else {
                    a.locked_description.as_str()
                }),''')
    else:
        replace('    let chip_label = if toast.content.gamerscore == 0 {','''    let zh = pengvin_core::hud::menu_zh_cn();
    let (name,desc) = achievement_zh::text(&toast.content.id,&toast.content.name,&toast.content.description,zh);
    let chip_label = if toast.content.gamerscore == 0 && zh {
        "白金".to_string()
    } else if toast.content.gamerscore == 0 {''')
        replace('canvas.fit_scaled_text(Font::Value, &toast.content.name,','canvas.fit_scaled_text(Font::Value, name,')
        replace('canvas.fit_text(Font::Label, &toast.content.description,','canvas.fit_text(Font::Label, desc,')
    s+='\nmod achievement_zh {\n'+(here/'achievement_zh.rs').read_text()+'\n}\n'
    path.write_text(s)
    log(('launcher' if gui else 'toast')+' achievement strings applied')

def extend_font(path):
    import struct,re
    from PIL import Image,ImageDraw,ImageFont
    raw=path.read_bytes()
    if struct.unpack_from('<4sII',raw)!=(b'PHUD',1,3):
        raise ValueError('unsupported PHUD format')
    pairs=re.findall(r'\("([^"]+)", "([^"]+)"\)',(here/'achievement_zh.rs').read_text())
    if len(pairs)!=55: raise ValueError('expected 55 translations')
    font,index=subprocess.check_output(['fc-match','-f','%{file}\n%{index}','Noto Sans CJK SC'],text=True).splitlines()
    index=int(index)
    if 'Noto Sans CJK SC' not in ImageFont.truetype(font,16,index=index).getname()[0]:
        raise ValueError('install Noto Sans CJK SC')
    b=bytearray(raw[:84])
    for scale in range(3):
     off=12+24*scale
     s,w,h,a,g,n=struct.unpack_from('<6I',raw,off)
     atlas=bytearray(raw[a:a+w*h]);records=bytearray(raw[g:g+n*16])
     for style in [0,1]:
      chars=sorted(set(''.join(pair[1-style] for pair in pairs)+('白金' if style==0 else '')))
      chars=[c for c in chars if not any(records[j*16]==style and struct.unpack_from('<H',records,j*16+6)[0]==ord(c) for j in range(n))]
      if not chars: continue
      size=round((15 if style else 13)*s/1000)
      ft=ImageFont.truetype(font,size,index=index)
      step=size+3; row=size+6; cols=w//step
      im=Image.new('L',(w,((len(chars)+cols-1)//cols)*row)); draw=ImageDraw.Draw(im)
      for j,c in enumerate(chars):
       x=j%cols*step;y=j//cols*row
       draw.text((x+1,y+size+1),c,font=ft,fill=255,anchor='ls')
       assert im.crop((x,y,x+step,y+row)).getbbox(),c
       records+=struct.pack('<BBBbhHHHi',style,step,row,-1,-size-1,ord(c),x,y+h,size*64)
      atlas+=im.tobytes(); h+=im.height; n+=len(chars)
      log(f"scale={s} style={style} added={len(chars)}")
     struct.pack_into('<6I',b,off,s,w,h,len(b),len(b)+len(atlas),n)
     b+=atlas+records
    path.write_bytes(b)

def prepare(root,rel):
    # Use unmodified siblings for relative include_bytes!/include_str! paths.
    for base,part in [(Path('.'),rel.parts[0]),(rel.parent,rel.name),(rel,'src')]:
        (root/base).mkdir(exist_ok=True)
        for child in (source/base).iterdir():
            if child.name not in (part,'.git','target'):
                (root/base/child.name).symlink_to(child)
    tree=root/rel/'src'
    if any(f.is_symlink() for f in (source/rel/'src').rglob('*')):
        raise ValueError('symlinks in crate')
    shutil.copytree(source/rel/'src',tree)
    if rel.name=='pengvin-vk':
        achievements(tree,False)
    elif rel.name=='pengvin':
        achievements(tree,True)
    elif rel.name=='pengvin-canvas':
        extend_font(tree/'font.bin')
    else:
        raise ValueError('unexpected crate')

def run():
    args=sys.argv[1:]
    pkg=os.environ.get('CARGO_PKG_NAME')
    rel=Path('apps' if pkg=='pengvin' else 'crates')/pkg
    if Path(os.environ['CARGO_MANIFEST_DIR']) != source/rel: return
    expected=source/rel/'src'/('main.rs' if pkg=='pengvin' else 'lib.rs')
    idx=next((i for i,s in enumerate(args) if s.endswith('.rs') and Path(s).absolute()==expected),None)
    if idx is None: return
    with tempfile.TemporaryDirectory(prefix='menu-zh-',dir=here.parent/'target') as temp:
        root=Path(temp)
        prepare(root,rel)
        args[idx]=str(root/expected.relative_to(source))
        args.append('--remap-path-prefix='+temp+'='+str(source))
        with tempfile.TemporaryFile() as errors:
            result=subprocess.run(args,stderr=errors,close_fds=False)
            errors.seek(0)
            if result.returncode:
                log(pkg+' original fallback: '+errors.read(1200).decode(errors='replace'))
                return
            log(pkg+' localized')
            shutil.copyfileobj(errors,sys.stderr.buffer)
            sys.exit(0)
if __name__!='__main__': pass
elif sys.argv[1:]==['--check']:
    source=here.parent.parent/'current/source'
    for name in ['apps/pengvin','crates/pengvin-vk','crates/pengvin-canvas']:
        with tempfile.TemporaryDirectory() as t:
            prepare(Path(t),Path(name))
            print(name,'检查通过')
    sys.exit(0)
else:
    try: run()
    except Exception as exc: log(str(exc)+'; using upstream')
    os.execvp(sys.argv[1],sys.argv[1:])
