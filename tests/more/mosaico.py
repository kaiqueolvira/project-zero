# Junta fotos da pasta de saída num mosaico: mosaico.py <app> foto1 foto2...
import sys; from PIL import Image; from pathlib import Path
d=Path(__file__).parent/'saida'/sys.argv[1]; fs=sys.argv[2:]; im=Image.new('RGB',(2560,800*((len(fs)+1)//2)))
for i,f in enumerate(fs): im.paste(Image.open(d/(f+'.png')).convert('RGB'),((i%2)*1280,(i//2)*800))
im.save(d/'mosaico.png')
