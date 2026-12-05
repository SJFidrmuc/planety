//! Texty výkladu horoskopu (generováno ze společného zdroje pro web i Rust, neupravuj ručně)

pub struct ZnameniT { pub nazev: &'static str, pub lok: &'static str, pub glyf: &'static str, pub adv: &'static str, pub slunce: &'static str, pub mesic: &'static str, pub asc: &'static str, pub mc: &'static str }

pub const ZNAMENI: [ZnameniT; 12] = [
    ZnameniT { nazev: "Beran", lok: "v Beranu", glyf: "♈", adv: "přímo, odvážně a s chutí začínat", slunce: "Slunce v Beranu dává odvahu, přímost a chuť jít první. Člověk potřebuje akci, výzvy a svobodu rozhodovat sám; hůř se snáší čekání a zdlouhavé kompromisy.", mesic: "Měsíc v Beranu: city jsou rychlé a přímé, vzplanou a brzy odezní. Pocit bezpečí přináší aktivita a samostatnost.", asc: "navenek působí přímočaře, odvážně a energicky; do situací vstupuje rychle a bez zdlouhavého rozmýšlení.", mc: "k samostatnosti, vůdčím rolím a podnikání" },
    ZnameniT { nazev: "Býk", lok: "v Býku", glyf: "♉", adv: "klidně, vytrvale a s citem pro jistotu a smyslové požitky", slunce: "Slunce v Býku vede ke klidu, vytrvalosti a smyslu pro hodnotu věcí. Člověk potřebuje jistotu, krásu a pomalejší tempo; je spolehlivý, ale těžko mění zvyklosti.", mesic: "Měsíc v Býku: city jsou stálé a klidné. Pocit bezpečí přináší pohodlí, dobré jídlo, dotek a předvídatelnost.", asc: "navenek působí klidně, spolehlivě a pevně; do situací vstupuje pomalu, ale vytrvale.", mc: "k povoláním s trvalou hodnotou, jako jsou finance, řemeslo, umění nebo práce s přírodou" },
    ZnameniT { nazev: "Blíženci", lok: "v Blížencích", glyf: "♊", adv: "zvídavě, pohotově a s potřebou rozmanitosti", slunce: "Slunce v Blížencích dává zvídavost, výřečnost a rychlý úsudek. Člověk potřebuje rozmanitost, informace a kontakt s lidmi; hrozí roztříštěnost.", mesic: "Měsíc v Blížencích: nálady se rychle střídají a emoce se zpracovávají mluvením a přemýšlením. Pocit bezpečí přináší informace a kontakt.", asc: "navenek působí přátelsky, hovorně a pohotově; kontakty navazuje snadno.", mc: "ke komunikaci, psaní, obchodu, vzdělávání a práci s informacemi" },
    ZnameniT { nazev: "Rak", lok: "v Raku", glyf: "♋", adv: "citlivě, pečujícím způsobem a s potřebou bezpečí", slunce: "Slunce v Raku dává citlivost, péči a silné pouto k rodině a domovu. Člověk potřebuje bezpečí a citovou blízkost; snaha chránit se však někdy brání otevřenosti.", mesic: "Měsíc v Raku: city jsou hluboké a ochranitelské, silná je vazba na domov a rodinu. Pocit bezpečí přináší blízkost a péče.", asc: "navenek působí citlivě, ohleduplně a zdrženlivě; nejprve se chrání a teprve potom se otevře.", mc: "k povoláním spojeným s péčí, domovem, jídlem nebo rodinou" },
    ZnameniT { nazev: "Lev", lok: "ve Lvu", glyf: "♌", adv: "hrdě, velkoryse a s potřebou uznání", slunce: "Slunce ve Lvu dává sebevědomí, velkorysost a potřebu tvořit a zářit. Člověk potřebuje uznání a vřelé vztahy; hrozí pýcha a snaha být stále středem pozornosti.", mesic: "Měsíc ve Lvu: city jsou vřelé a dramatické, silná je potřeba být oceněn a milován. Pocit bezpečí přináší pozornost a radost z tvoření.", asc: "navenek působí sebevědomě, vřele a důstojně; přitahuje pozornost.", mc: "k tvůrčím a vedoucím rolím, kde je vidět osobní podpis" },
    ZnameniT { nazev: "Panna", lok: "v Panně", glyf: "♍", adv: "pečlivě, prakticky a se smyslem pro detail", slunce: "Slunce v Panně dává pečlivost, praktičnost a touhu být užitečný. Člověk potřebuje řád a smysluplnou práci; často bývá přísný sám na sebe.", mesic: "Měsíc v Panně: city se projevují zdrženlivě a prakticky, často péčí a pomocí. Pocit bezpečí přináší řád a pocit užitečnosti.", asc: "navenek působí skromně, ohleduplně a rozvážně; nejprve pozoruje a hodnotí.", mc: "ke službě, analýze, zdravotnictví a pečlivému řemeslu" },
    ZnameniT { nazev: "Váhy", lok: "ve Vahách", glyf: "♎", adv: "diplomaticky, s citem pro harmonii a spravedlnost", slunce: "Slunce ve Vahách dává cit pro harmonii, spravedlnost a vztahy. Člověk potřebuje partnera a rovnováhu; slabinou bývá váhání při rozhodování.", mesic: "Měsíc ve Vahách: citová pohoda závisí na harmonii ve vztazích a v okolí. Pocit bezpečí přináší společnost a klid bez konfliktů.", asc: "navenek působí půvabně, taktně a diplomaticky; snaží se zapůsobit příjemně a vyvážit okolí.", mc: "k diplomacii, právu, umění a práci ve spolupráci s lidmi" },
    ZnameniT { nazev: "Štír", lok: "ve Štíru", glyf: "♏", adv: "intenzivně, do hloubky a s vášní pro pravdu", slunce: "Slunce ve Štíru dává intenzitu, vytrvalost a schopnost jít do hloubky věcí. Člověk potřebuje upřímnost a proměnu; hrozí podezíravost a ulpívání.", mesic: "Měsíc ve Štíru: city jsou silné, skryté a ulpívavé. Pocit bezpečí přináší hluboká důvěra a upřímnost.", asc: "navenek působí zdrženlivě, intenzivně a tajemně; pohled i přítomnost působí silně.", mc: "k hlubokému zkoumání, psychologii, krizové práci a financím" },
    ZnameniT { nazev: "Střelec", lok: "ve Střelci", glyf: "♐", adv: "otevřeně, optimisticky a s touhou po svobodě a poznání", slunce: "Slunce ve Střelci dává optimismus, otevřenost a touhu po poznání a svobodě. Člověk potřebuje smysl a rozhled; hrozí netrpělivost a přílišná přímost.", mesic: "Měsíc ve Střelci: city jsou otevřené a optimistické, silná je potřeba volnosti a pohybu. Pocit bezpečí přináší smysl a rozhled.", asc: "navenek působí otevřeně, optimisticky a přímo; připomíná cestovatele a vypravěče.", mc: "ke vzdělávání, cestování, publikování a poradenství" },
    ZnameniT { nazev: "Kozoroh", lok: "v Kozorohu", glyf: "♑", adv: "vážně, cílevědomě a s respektem k odpovědnosti", slunce: "Slunce v Kozorohu dává cílevědomost, odpovědnost a trpělivost. Člověk potřebuje budovat něco trvalého a být respektován; hrozí přílišná vážnost a tvrdost.", mesic: "Měsíc v Kozorohu: city jsou ukázněné a zdrženlivé, projevují se až s důvěrou. Pocit bezpečí přináší jistota, řád a splněné povinnosti.", asc: "navenek působí vážně, rezervovaně a zodpovědně; budí respekt.", mc: "ke vedení, správě, organizaci a budování kariéry krok za krokem" },
    ZnameniT { nazev: "Vodnář", lok: "ve Vodnáři", glyf: "♒", adv: "nezávisle, originálně a se smyslem pro skupinu a budoucnost", slunce: "Slunce ve Vodnáři dává nezávislost, originalitu a smysl pro společné dobro. Člověk potřebuje svobodu a nové myšlenky; hrozí odstup a tvrdohlavost.", mesic: "Měsíc ve Vodnáři: city jsou rozumově zpracované a nezávislé, silná je potřeba odstupu. Pocit bezpečí přináší svoboda a přátelé.", asc: "navenek působí nezávisle, přátelsky a trochu nekonvenčně; zachovává si odstup.", mc: "k vědě, technologiím, inovacím a práci pro společnost" },
    ZnameniT { nazev: "Ryby", lok: "v Rybách", glyf: "♓", adv: "snivě, soucitně a intuitivně", slunce: "Slunce v Rybách dává soucit, představivost a vnímavost k jemným nuancím. Člověk potřebuje klid a prostor pro snění; hrozí únik před realitou.", mesic: "Měsíc v Rybách: city jsou jemné, empatické a snadno přebírají nálady okolí. Pocit bezpečí přináší klid, hudba, příroda a ústraní.", asc: "navenek působí jemně, snově a vnímavě; přizpůsobuje se okolí.", mc: "k pomáhajícím, uměleckým a duchovním oborům" },
];

/// (název, symbol, význam)
pub const PLANETY: [(&str, &str, &str); 11] = [
    ("Slunce", "☉", "jádro osobnosti, vůle a životní směr"),
    ("Měsíc", "☽", "city, nálady, potřeba bezpečí a návyky"),
    ("Merkur", "☿", "myšlení, komunikace a učení"),
    ("Venuše", "♀", "vztahy, láska, hodnoty a smysl pro krásu"),
    ("Mars", "♂", "energie, odvaha, touha a schopnost prosadit se"),
    ("Jupiter", "♃", "růst, štěstí, optimismus a hledání smyslu"),
    ("Saturn", "♄", "odpovědnost, hranice, disciplína a zrání"),
    ("Uran", "♅", "svoboda, originalita a náhlé změny"),
    ("Neptun", "♆", "intuice, představivost, ideály a rozpouštění hranic"),
    ("Pluto", "♇", "hluboká proměna, moc a obnova"),
    ("Severní uzel", "☊", "směr osobního růstu a životní úkol"),
];

pub const DOMY: [&str; 12] = [
    "osobnost, vzhled a první dojem",
    "peníze, majetek a vlastní hodnoty",
    "komunikace, sourozenci, učení a blízké okolí",
    "domov, rodina a kořeny",
    "tvořivost, láska, děti a radost ze života",
    "práce, každodenní povinnosti a zdraví",
    "partnerství a spolupráce",
    "sdílené zdroje, krize a proměna",
    "cestování, vzdělání, filozofie a víra",
    "kariéra, povolání a společenské postavení",
    "přátelé, skupiny a naděje",
    "podvědomí, ústraní a skryté věci",
];

pub const ASPEKT_GLYF: [&str; 6] = ["☌", "*", "□", "△", "Q", "☍"];

pub const ASPEKT_POPIS: [&str; 6] = [
    "spojení: oba principy splývají a vzájemně se posilují",
    "příležitost: oba principy spolupracují, pokud se o to člověk zasadí",
    "napětí: vyvolává tlak k činu a růst přes překonávání překážek",
    "přirozená harmonie: oba principy si snadno rozumějí",
    "potřeba přizpůsobení: oba principy k sobě nesedí a vyžadují úpravu",
    "polarita: hledání rovnováhy mezi dvěma protilehlými principy",
];

pub const ZIVLY: [(&str, &str); 4] = [
    ("oheň", "energie, nadšení a aktivita"),
    ("země", "praktičnost, stabilita a smysl pro realitu"),
    ("vzduch", "myšlení, komunikace a kontakt s lidmi"),
    ("voda", "city, intuice a empatie"),
];

pub const MODALITY: [(&str, &str); 3] = [
    ("kardinální", "iniciativa a schopnost začínat"),
    ("pevná", "vytrvalost a stabilita"),
    ("proměnlivá", "přizpůsobivost a ochota ke změně"),
];

pub const ZPETNY: &str = "Zpětný chod (R) obrací energii planety více dovnitř: tento princip se projevuje méně nápadně, vyžaduje promyšlení a často se k němu člověk vrací.";
pub const UPOZORNENI: &str = "Výklad vychází z tradiční západní astrologie. Je určen jako inspirace a zábava; není to předpověď budoucnosti ani odborná rada.";
