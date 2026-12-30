# Bloco 9: mais 20 idiomas no Text(valor; formato; idioma). Aplicado uma vez à cópia de trabalho.
W='target/apcopia/crates/power/'
L={
'no':("januar februar mars april mai juni juli august september oktober november desember","søndag mandag tirsdag onsdag torsdag fredag lørdag"),
'fi':("tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu","sunnuntai maanantai tiistai keskiviikko torstai perjantai lauantai"),
'cs':("leden únor březen duben květen červen červenec srpen září říjen listopad prosinec","neděle pondělí úterý středa čtvrtek pátek sobota"),
'sk':("január február marec apríl máj jún júl august september október november december","nedeľa pondelok utorok streda štvrtok piatok sobota"),
'hu':("január február március április május június július augusztus szeptember október november december","vasárnap hétfő kedd szerda csütörtök péntek szombat"),
'ro':("ianuarie februarie martie aprilie mai iunie iulie august septembrie octombrie noiembrie decembrie","duminică luni marți miercuri joi vineri sâmbătă"),
'hr':("siječanj veljača ožujak travanj svibanj lipanj srpanj kolovoz rujan listopad studeni prosinac","nedjelja ponedjeljak utorak srijeda četvrtak petak subota"),
'sl':("januar februar marec april maj junij julij avgust september oktober november december","nedelja ponedeljek torek sreda četrtek petek sobota"),
'ca':("gener febrer març abril maig juny juliol agost setembre octubre novembre desembre","diumenge dilluns dimarts dimecres dijous divendres dissabte"),
'gl':("xaneiro febreiro marzo abril maio xuño xullo agosto setembro outubro novembro decembro","domingo luns martes mércores xoves venres sábado"),
'et':("jaanuar veebruar märts aprill mai juuni juuli august september oktoober november detsember","pühapäev esmaspäev teisipäev kolmapäev neljapäev reede laupäev"),
'lv':("janvāris februāris marts aprīlis maijs jūnijs jūlijs augusts septembris oktobris novembris decembris","svētdiena pirmdiena otrdiena trešdiena ceturtdiena piektdiena sestdiena"),
'lt':("sausis vasaris kovas balandis gegužė birželis liepa rugpjūtis rugsėjis spalis lapkritis gruodis","sekmadienis pirmadienis antradienis trečiadienis ketvirtadienis penktadienis šeštadienis"),
'ru':("январь февраль март апрель май июнь июль август сентябрь октябрь ноябрь декабрь","воскресенье понедельник вторник среда четверг пятница суббота"),
'uk':("січень лютий березень квітень травень червень липень серпень вересень жовтень листопад грудень","неділя понеділок вівторок середа четвер пʼятниця субота"),
'bg':("януари февруари март април май юни юли август септември октомври ноември декември","неделя понеделник вторник сряда четвъртък петък събота"),
'el':("Ιανουάριος Φεβρουάριος Μάρτιος Απρίλιος Μάιος Ιούνιος Ιούλιος Αύγουστος Σεπτέμβριος Οκτώβριος Νοέμβριος Δεκέμβριος","Κυριακή Δευτέρα Τρίτη Τετάρτη Πέμπτη Παρασκευή Σάββατο"),
'ja':("1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月","日曜日 月曜日 火曜日 水曜日 木曜日 金曜日 土曜日"),
'zh':("一月 二月 三月 四月 五月 六月 七月 八月 九月 十月 十一月 十二月","星期日 星期一 星期二 星期三 星期四 星期五 星期六"),
'ko':("1월 2월 3월 4월 5월 6월 7월 8월 9월 10월 11월 12월","일요일 월요일 화요일 수요일 목요일 금요일 토요일"),
}
p=W+'src/fxm.rs'; s=open(p,encoding='utf8',newline='').read()
def tr(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
q=lambda t: '['+', '.join('"%s"'%x for x in t.split())+']'
for k,(m,d) in L.items(): assert len(m.split())==12 and len(d.split())==7,k
c='/// Meses e dias dos demais idiomas aceitos por Text.\nconst OUTROS: &[(&str, [&str; 12], [&str; 7])] = &[\n'+''.join(f'    ("{k}", {q(m)}, {q(d)}),\n' for k,(m,d) in L.items())+'];\n'
tr('fn lingua(l: &str)',c+'fn lingua(l: &str)')
tr('"pl" => "pl", x => return Err','"pl" => "pl", "nb" | "nn" => "no", x if OUTROS.iter().any(|o| o.0 == x) => OUTROS.iter().find(|o| o.0 == x).map_or("pt", |o| o.0), x => return Err')
tr('Use pt, en, es, fr, de, it, nl, sv, da, tr ou pl")','Use pt, en, es, fr, de, it, nl, sv, da, tr, pl, no, fi, cs, sk, hu, ro, hr, sl, ca, gl, et, lv, lt, ru, uk, bg, el, ja, zh ou ko")')
tr('"pl" => (&MES_PL, &DIA_PL), _ => (&MESES, &DIAS)','"pl" => (&MES_PL, &DIA_PL), _ => OUTROS.iter().find(|o| o.0 == l).map_or((&MESES, &DIAS), |o| (&o.1, &o.2))')
tr('if k == 3 { tres(nm) }','if k == 3 && !matches!(l, "ja" | "zh" | "ko") { tres(nm) }')
# separadores: ponto de milhar e vírgula também em da, it, nl, tr, id; ponto decimal em ja, zh e ko
tr('if l == "de" || l == "es" { return Ok(s) } let grupo = if en','if matches!(l, "de" | "es" | "it" | "nl" | "da" | "tr" | "ro" | "hr" | "sl" | "ca" | "gl" | "el") { return Ok(s) } let en = en || matches!(l, "ja" | "zh" | "ko"); let grupo = if en')
open(p,'w',encoding='utf8',newline='').write(s)
