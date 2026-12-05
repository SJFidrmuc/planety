# Plán vývoje – horoskop (větev `horoskop`)

Platí jen pro offline verzi (Rust). Webová verze se zatím nerozšiřuje.

## Rozhodnuto
- Pořadí: A → B → C → D → E, vše ve větvi `horoskop`.
- Tranzity: kalendář tranzitů (měsíc či rok), ne jen jeden den.
- Elekce (vyhledávání vhodného času) se odkládá, pravidla jsou sporná.
- Primární direkce se do plánu nezařazují.

## Verze
| Verze | Obsah | Stav |
|---|---|---|
| A | Velikost písma a vysoká rozlišení, tmavý/světlý/automatický režim | hotovo |
| B | Synastrie: druhá osoba, dvojité kolo, aspekty A×B, domy, výklad | hotovo |
| C | Tranzity: vnější kruh kolem natálu, aspekty, kalendář přesných dat včetně zpětných pohybů | hotovo |
| D | Solární revoluce (Slunce na natální délce) a sekundární progrese | hotovo |
| E | Kompozit (středy bodů po kratším oblouku) a Davison (střední čas a místo) | hotovo |
| F | Elekce | odloženo |

## Poznámky k ověření
- Solár: Slunce musí vyjít na natální délku (srovnání s JPL Horizons).
- Tranzity a progrese: polohy z ověřeného jádra, ruční kontrola známých tranzitů (např. návrat Saturnu).
- Synastrie: symetrie A→B a B→A.
- Kompozit a Davison: nemají nezávislé reference, ověřuje se jen vnitřní konzistence; postup pro domy kompozitu se uvede v textu.

## Vydání

Každý program má vlastní vydání na GitHubu podle značky: `planety-v1.0.0` zveřejní jen `planety.exe`, `horoskop-v1.0.0` jen `horoskop.exe`. Běžné pushe dál vytvářejí jen testovací artefakt. Značka sestaví kód z větve, na které leží.
