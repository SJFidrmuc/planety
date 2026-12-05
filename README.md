# Planety a horoskop

Dvě jednoduché aplikace v Rustu (eframe/egui) pro Windows 64, které sdílejí výpočetní jádro:

- **planety** – poloha planet, jejich měsíců, komet a sond podle data (viz větev `main`)
- **horoskop** – natální mapa (západní tropický zvěrokruh) s výkladem

K horoskopu existuje i webová verze: `web/horoskop.html` (jeden soubor, stačí otevřít v prohlížeči).

## Plán
Podrobnosti jsou v `claude/plan-vyvoje.md`. Platí jen pro offline verzi (Rust).

| Verze | Obsah | Stav |
|---|---|---|
| A | Velikost písma, vysoká rozlišení, tmavý/světlý režim | hotovo |
| B | Synastrie | hotovo |
| C | Tranzity včetně kalendáře | hotovo |
| D | Solární revoluce a sekundární progrese | hotovo |
| E | Kompozit a Davison | hotovo |

## Sestavení
1. Nainstaluj Rust z https://rustup.rs (na Windows zvol MSVC toolchain).
2. `cargo build --release`
3. Programy jsou v `target\release\planety.exe` a `target\release\horoskop.exe`.

Případně nech program sestavit GitHub Actions: workflow `.github/workflows/build.yml` vyrobí oba `.exe`
a nabídne je ke stažení v záložce Actions (artefakt `planety-horoskop-win64`).

## Horoskop – ovládání
- Zadej datum a čas narození (místní čas) a místo. Místo vybereš ze seznamu měst s porodnicí (souřadnice jsou
  orientační, střed města) nebo zadáš souřadnice ručně. Z map je zkopíruješ (pravé tlačítko na místo) a vložíš
  do pole „vložit z map“ ve tvaru `50.0755, 14.4378`.
- Časové pásmo se nastaví podle místa. Používá databázi IANA včetně historie a letního času
  (např. Praha 1975 bez letního času, 1985 s ním). Pro místa mimo seznam vyber pásmo nebo zadej pevný posun od UTC.
- Soustavy domů: Placidus (výchozí), Koch, Regiomontanus, rovnodomní, celá znamení, Porphyrius.
  V polárních šířkách se Placidus a Koch nahradí Porphyriem.
- Pokud neznáš čas narození, odškrtni „čas znám“: počítá se poledne a nezobrazí se domy ani ascendent.
- Synastrie (vztah dvou lidí): zaškrtni „Dvě osoby“ a zadej narození osoby B. Kolo je dvojité (osoba A uvnitř s jejími
  domy, osoba B vně) s aspekty mezi oběma mapami. Záložky Tabulky (aspekty A × B, planety obou osob) a Výklad vztahu
  (souhrn, nejdůležitější vazby, planety jedné osoby v domech druhé), dále samostatný výklad A a B. Export (HTML, SVG, TXT)
  vyrobí zprávu o synastrii. Orby aspektů mezi mapami jsou užší než v natálu.
- Tranzity: v režimu „Tranzity“ zadáš okamžik (výchozí je teď). Kolo ukazuje natál uvnitř a tranzitní planety vně
  s aspekty tranzit → natál (užší orby: Slunce a Mars 2°, Měsíc 1°, Jupiter a Saturn 2,5°, ostatní 1,5–2°; sextil 75 %).
  Záložka Kalendář vypíše přesná data dovršení aspektů (konjunkce, sextil, kvadratura, trigon, opozice) za 1 až 24 měsíců,
  včetně zpětných průchodů („průchod 2/3“). Jupiter až Pluto jsou vždy zahrnuty, Slunce až Mars a Měsíc jde zapnout.
  Data se počítají v časovém pásmu osoby; přesnost je řádově hodiny, u pomalých planet až den. Výklad shrnuje nejdůležitější
  tranzity a polohu Marsu až Pluta v natálních domech. Export (HTML, SVG, TXT) obsahuje i kalendář, pokud je spočítaný.
- Solární revoluce: v režimu „Solární revoluce“ zadáš rok a místo pobytu (výchozí je místo narození, tlačítko ho zkopíruje).
  Program najde okamžik, kdy se Slunce vrátí na natální délku (iterace, shoda do 1e-6°), a spočítá pro něj mapu včetně domů.
  Záložky: Kolo revoluce, Natál × revoluce (dvojité kolo), Tabulky, Výklad (téma roku, planety na osách, aspekty k natálu).
- Sekundární progrese: režim „Progrese“ posune natál podle pravidla den za rok (tropický rok 365,2422 dne) k zadanému datu.
- Společná mapa páru: režim „Společná mapa páru“ nabízí kompozit (středy odpovídajících bodů po kratším oblouku; domy ze středu MC a průměrné šířky, bez rychlostí planet) a Davisonův horoskop (skutečná mapa pro střední okamžik a místo narození). Kolo, tabulky, výklad a export (HTML, SVG, TXT). Postupy výpočtu domů kompozitu se u autorů liší; nemá nezávislou referenci, ověřena je vnitřní shoda (shodné mapy dají původní mapu).
  Kolo ukazuje natál uvnitř a progresivní planety vně, aspekty mají orb 1°. Progresují se planety; domy a osy zůstávají natální.
- Vzhled (levý panel): motiv Automaticky (podle systému) / Světlý / Tmavý a velikost rozhraní 70–250 %
  (tlačítka A−, A+, nebo Ctrl a +/−). Volba se pamatuje v `%APPDATA%\Horoskop\nastaveni.txt`.
  Zpráva HTML používá vždy světlé kolo, aby se dobře tiskla.
- Export (levý panel): zpráva HTML (kolo, tabulky a výklad; otevře se v prohlížeči a jde vytisknout nebo uložit do PDF),
  kolo jako SVG a textový výklad. Soubory se ukládají do `Dokumenty\Horoskopy`.
- Záložky: Kolo (kresba horoskopu), Tabulky (polohy, domy, aspekty), Výklad (text, jde zkopírovat do schránky).

## Přesnost a ověření
- Planety: Keplerovy elementy JPL (E. M. Standish, platné 1800–2050), Pluto stejně. Jupiter a Saturn mají navíc
  empirickou korekci proloženou podle JPL Horizons (1900–2050). Měsíc: zkrácená řada J. Meeuse.
- Testy porovnávají zdánlivé geocentrické délky s JPL Horizons pro 1950, 1985, 2000 a 2023: planety do 0,02°,
  Jupiter až Uran do 0,03°, Měsíc do 0,06° (v praxi kolem 0,03°). Slunce sedí na rovnodennosti a slunovraty,
  ascendent a medium coeli se kontrolují geometricky (ascendent leží na obzoru, medium coeli na poledníku).
  Placidus se kontroluje dělením denních oblouků. Příklad: Albert Einstein, 14. 3. 1879, 11:30 LMT v Ulmu.
- Koch a Regiomontanus jsou implementované podle definic, ale nemají nezávislé referenční hodnoty.
- Mimo roky 1800–2050 přesnost klesá. Světelné zpoždění, aberrace i nutace jsou započteny.

## Výklad
Texty vycházejí z tradiční západní astrologie a skládají se z významu planety, znamení, domu a aspektu.
Jsou určené jako inspirace, nejsou předpovědí ani odbornou radou. Zdrojem textů je `src/texty.rs`
(a stejné texty jsou ve `web/horoskop.html`).

## Licence písma
Ke kreslení astrologických symbolů se přibaluje písmo DejaVu Sans (`assets/`), jeho licence je v `assets/DejaVu-LICENSE.txt`.
