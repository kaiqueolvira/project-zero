#!/usr/bin/env bash
# Põe apps novos numa pasta do grupo. Uso: instala.sh <pasta de crates/more ou da cópia> <app...>
N=$(cd "$(dirname "$0")" && pwd -W); D=$1; shift
mods() { for m in "$@"; do grep -q "mod $m;" $D/src/lib.rs || sed -i "0,/^mod base;/s//mod base; mod $m;/" $D/src/lib.rs; done; }
for a in "$@"; do
  cp $N/$a.rs $D/src/; mkdir -p $D/ui/$a; cp -r $N/$a/. $D/ui/$a/
  for x in mais tab pagina; do [ -f $N/${a}_$x.rs ] && cp $N/${a}_$x.rs $D/src/ && mods ${a}_$x; done
  case $a in
    midia) mkdir -p $D/ui/comum; for j in gravar relogio ruido; do mv $D/ui/midia/$j.js $D/ui/comum/; done; sed -i 's/^fn docx/pub(crate) fn docx/' $D/src/arquivos_ver.rs;;
    video) grep -q Media_Transcoding $D/Cargo.toml || sed -i 's/"Media_Ocr"/"Media", "Media_Core", "Media_MediaProperties", "Media_SpeechSynthesis", "Media_Transcoding", "Media_Ocr"/' $D/Cargo.toml;;
    estudio) grep -q editar_estudio $D/ui/arquivos/visor.js || python -X utf8 $N/visor.py $D/ui/arquivos/visor.js;;
  esac
done
