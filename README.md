# Planety – poloha těles sluneční soustavy podle data

Jednoduchá aplikace v Rustu (eframe/egui) pro Windows 64. Zobrazuje planety, jejich měsíce,
komety a sondy (Voyager 1 a 2, Pioneer 10 a 11, New Horizons) od startu přes průlety až do současnosti.

## Sestavení
1. Nainstaluj Rust z https://rustup.rs (na Windows zvol MSVC toolchain).
2. V této složce spusť: `cargo build --release`
3. Program je v `target\release\planety.exe`.

Případně nahraj složku na GitHub – workflow `.github/workflows/build.yml` sestaví `planety.exe`
a nabídne ho ke stažení v záložce Actions.

## Ovládání
- Datum a čas lze psát nebo tažením měnit; tlačítka posouvají o den, měsíc, rok, desetiletí.
- Přehrát a rychlost animace, přepínač zobrazení (sluneční soustava / vnitřní planety / až k sondám) a měřítka.
- Kolečko myši = zoom, tažení = posun, dvojklik = původní pohled, klik na planetu = detail s měsíci.

## Data a přesnost
- Planety: Keplerovy elementy JPL (Standish), platné zhruba 1800–2050.
- Měsíce: střední elementy JPL SSD, kruhové dráhy.
- Komety a sondy: kuželosečky z osculačních elementů JPL SBDB a Horizons; sondy po úsecích mezi průlety,
  odchylky řádu 0,1 AU. Zobrazení je orientační, ne navigační.
