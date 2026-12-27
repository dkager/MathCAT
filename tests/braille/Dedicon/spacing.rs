// Spaties tussen een getal en een eenheid (rapport § 2.3 en § 2.4).
// Een eenheid staat in een mi of mtext; de eventuele spatie staat in de eenheid of aan het eind van de mn.

/// Spatie aan het begin van een mi met de eenheid.
mod eenheid_in_mi {
    use crate::common::*;
    use anyhow::Result;

    /// Getal met eenheid in een mi cm, zonder spatie. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn zonder_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mi>cm</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm, met een vaste spatie (U+00A0) aan het begin van de mi. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mi>&#xA0;cm</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm, met een gewone spatie aan het begin van de mi. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mi> cm</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm tot de macht 3, zonder spatie. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn macht_zonder_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mi>cm</mi><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm tot de macht 3, met een vaste spatie (U+00A0) aan het begin van de mi. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn macht_vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mi>&#xA0;cm</mi><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm tot de macht 3, met een gewone spatie aan het begin van de mi. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn macht_gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mi> cm</mi><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm^3"#)?;
        return Ok(());
    }
}

/// Spatie aan het eind van de mn voor een eenheid in een mi.
mod eenheid_in_mi_spatie_in_mn {
    use crate::common::*;
    use anyhow::Result;

    /// Getal met eenheid in een mi cm, met een vaste spatie (U+00A0) aan het eind van de mn. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3&#xA0;</mn><mi>cm</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm, met een gewone spatie aan het eind van de mn. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3 </mn><mi>cm</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm tot de macht 3, met een vaste spatie (U+00A0) aan het eind van de mn. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn macht_vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3&#xA0;</mn><msup><mi>cm</mi><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mi cm tot de macht 3, met een gewone spatie aan het eind van de mn. Een vaste spatie blijft staan, een gewone spatie verdwijnt.
    #[test]
    fn macht_gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3 </mn><msup><mi>cm</mi><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3cm^3"#)?;
        return Ok(());
    }
}

/// Spatie aan het begin van een mtext met de eenheid.
mod eenheid_in_mtext {
    use crate::common::*;
    use anyhow::Result;

    /// Getal met eenheid in een mtext cm, zonder spatie. Voor een mtext komt altijd een spatie.
    #[test]
    fn zonder_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mtext>cm</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm, met een vaste spatie (U+00A0) aan het begin van de mtext. Voor een mtext komt altijd een spatie.
    #[test]
    fn vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mtext>&#xA0;cm</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm, met een gewone spatie aan het begin van de mtext. Voor een mtext komt altijd een spatie.
    #[test]
    fn gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mtext> cm</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm tot de macht 3, zonder spatie. Voor een mtext komt altijd een spatie.
    #[test]
    fn macht_zonder_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mtext>cm</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm tot de macht 3, met een vaste spatie (U+00A0) aan het begin van de mtext. Voor een mtext komt altijd een spatie.
    #[test]
    fn macht_vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mtext>&#xA0;cm</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm tot de macht 3, met een gewone spatie aan het begin van de mtext. Voor een mtext komt altijd een spatie.
    #[test]
    fn macht_gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mtext> cm</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Twee eenheden in een mtext, de tweede met een negatieve macht (scheikundeboek). Voor elke mtext komt een spatie.
    #[test]
    fn twee_eenheden_met_macht() -> Result<()> {
        let expr = r#"<math><mrow><mn>2,016</mn><mtext>g</mtext><msup><mtext>mol</mtext><mrow><mo>-</mo><mn>1</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"2,016 g mol^-1"#)?;
        return Ok(());
    }

    /// Eenheid voor een komma: geen spatie ertussen.
    #[test]
    fn voor_komma() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mtext>m</mtext><mo>,</mo><mn>2</mn><mtext>m</mtext></math>"#;
        test_braille("Dedicon", expr, r#"3 m, 2 m"#)?;
        return Ok(());
    }

    /// Het microteken µ (U+00B5) geeft dezelfde uitvoer als de Griekse letter μ (U+03BC).
    #[test]
    fn microteken() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mtext>µm</mtext></math>"#;
        test_braille("Dedicon", expr, r#"3 ~mm"#)?;
        return Ok(());
    }
}

/// Spatie aan het eind van de mn voor een eenheid in een mtext.
mod eenheid_in_mtext_spatie_in_mn {
    use crate::common::*;
    use anyhow::Result;

    /// Getal met eenheid in een mtext cm, met een vaste spatie (U+00A0) aan het eind van de mn. Voor een mtext komt altijd een spatie.
    #[test]
    fn vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3&#xA0;</mn><mtext>cm</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm, met een gewone spatie aan het eind van de mn. Voor een mtext komt altijd een spatie.
    #[test]
    fn gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3 </mn><mtext>cm</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm tot de macht 3, met een vaste spatie (U+00A0) aan het eind van de mn. Voor een mtext komt altijd een spatie.
    #[test]
    fn macht_vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3&#xA0;</mn><msup><mtext>cm</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Getal met eenheid in een mtext cm tot de macht 3, met een gewone spatie aan het eind van de mn. Voor een mtext komt altijd een spatie.
    #[test]
    fn macht_gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>3 </mn><msup><mtext>cm</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }
}

/// Spatie aan het eind van een mi (rapport § 2.4): een vaste spatie blijft staan, een gewone spatie verdwijnt.
mod spatie_aan_eind_van_mi {
    use crate::common::*;
    use anyhow::Result;

    /// Afkorting in een mi met een vaste spatie (U+00A0) aan het eind: de spatie blijft staan.
    #[test]
    fn vaste_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mi>opp.&#xA0;</mi><mi>I</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"opp. I"#)?;
        return Ok(());
    }

    /// Afkorting in een mi met een gewone spatie aan het eind: de spatie verdwijnt.
    #[test]
    fn gewone_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mi>opp. </mi><mi>I</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"opp.I"#)?;
        return Ok(());
    }

    /// Afkorting met nummer samen in een mi, met een gewone spatie ertussen (zo noteren jullie het voortaan): de spatie blijft staan.
    #[test]
    fn spatie_binnen_mi() -> Result<()> {
        let expr = r#"<math><mrow><mi>opp. I</mi><mo>+</mo><mi>opp. II</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"opp. I + opp. II"#)?;
        return Ok(());
    }
}

/// Samengestelde eenheid met een breukstreep (km/u) in mtext: voor een mtext komt altijd een spatie,
/// maar niet binnen een breuk (mfrac), en een eenheid krijgt in een breuk geen haakjes.
mod eenheid_met_breukstreep_in_mtext {
    use crate::common::*;
    use anyhow::Result;

    /// Getal met de eenheid km/u in een mtext, zonder spatie: één spatie voor de eenheid.
    #[test]
    fn zonder_spatie() -> Result<()> {
        let expr = r#"<math><mrow><mn>50</mn><mtext>km/u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Getal met de eenheid km/u in een mtext, met een vaste spatie (U+00A0) aan het begin van de mtext: één spatie voor de eenheid.
    #[test]
    fn vaste_spatie_in_mtext() -> Result<()> {
        let expr = r#"<math><mrow><mn>50</mn><mtext>&#xA0;km/u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Getal met de eenheid km/u in een mtext, met een gewone spatie aan het begin van de mtext: één spatie voor de eenheid.
    #[test]
    fn gewone_spatie_in_mtext() -> Result<()> {
        let expr = r#"<math><mrow><mn>50</mn><mtext> km/u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Getal met de eenheid km/u in een mtext, met een vaste spatie (U+00A0) aan het eind van de mn: één spatie voor de eenheid.
    #[test]
    fn vaste_spatie_in_mn() -> Result<()> {
        let expr = r#"<math><mrow><mn>50&#xA0;</mn><mtext>km/u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Getal met de eenheid km/u in een mtext, met een gewone spatie aan het eind van de mn: één spatie voor de eenheid.
    #[test]
    fn gewone_spatie_in_mn() -> Result<()> {
        let expr = r#"<math><mrow><mn>50 </mn><mtext>km/u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Samengestelde eenheid met een superscriptcijfer (²) in een mtext: dezelfde notatie als msup.
    #[test]
    fn superscriptcijfer_in_mtext() -> Result<()> {
        let expr = r#"<math><mn>5</mn><mtext>m/s²</mtext></math>"#;
        test_braille("Dedicon", expr, r#"5 m/s^2"#)?;
        return Ok(());
    }

    /// Eenheid met een superscriptmin en een superscriptcijfer (⁻²) in een mtext: samen één exponent.
    #[test]
    fn superscriptmin_in_mtext() -> Result<()> {
        let expr = r#"<math><mn>5</mn><mtext>m s⁻²</mtext></math>"#;
        test_braille("Dedicon", expr, r#"5 m s^-2"#)?;
        return Ok(());
    }

    /// Getal met km/u als echte breuk, teller en noemer elk in een mtext: geen haakjes, wel een spatie na het getal.
    #[test]
    fn breuk_met_mtext() -> Result<()> {
        let expr = r#"<math><mrow><mn>50</mn><mfrac><mtext>km</mtext><mtext>u</mtext></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }

    /// Eenheid m/s² als echte breuk met een macht in de noemer: geen haakjes.
    #[test]
    fn breuk_met_macht_in_noemer() -> Result<()> {
        let expr = r#"<math><mrow><mn>5</mn><mfrac><mtext>m</mtext><msup><mtext>s</mtext><mn>2</mn></msup></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"5 m/s^2"#)?;
        return Ok(());
    }

    /// Tekst met een spatie als teller van een breuk: ook die tekst krijgt geen haakjes.
    #[test]
    fn breuk_met_spatie_in_mtext() -> Result<()> {
        let expr = r#"<math><mfrac><mtext>aantal jongens</mtext><mtext>totaal</mtext></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"aantal jongens/totaal"#)?;
        return Ok(());
    }

    /// Woordformule met een deelstreep (mo) en een noemer met spaties: spaties rond de deelstreep en geen haakjes.
    #[test]
    fn deelstreep_voor_mtext_met_spaties() -> Result<()> {
        let expr = r#"<math><mtext>lening</mtext><mo>/</mo><mtext>looptijd in jaren</mtext><mo>=</mo><mn>10.000</mn><mo>/</mo><mn>4</mn><mo>=</mo><mi>€</mi><mn>2.500</mn></math>"#;
        test_braille("Dedicon", expr, r#"lening / looptijd in jaren = 10.000 / 4 = €2.500"#)?;
        return Ok(());
    }

    /// Eenheid km/u met een deelstreep (mo) tussen twee mtexts: spaties rond de deelstreep.
    /// NOTE: volgens de specificatie hoort de eenheid als geheel in één mtext, zie zonder_spatie.
    #[test]
    fn deelstreep_tussen_mtext() -> Result<()> {
        let expr = r#"<math><mrow><mn>30</mn><mtext>km</mtext><mo>/</mo><mtext>u</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"30 km / u"#)?;
        return Ok(());
    }

    /// Debiet in m³/s, met de macht aan het begin van een geneste rij: een spatie na het getal
    /// en spaties rond de deelstreep, dus geen haakjes om de macht.
    /// NOTE: volgens de specificatie hoort de eenheid als geheel in één mtext, zie superscriptcijfer_in_mtext.
    #[test]
    fn macht_voor_deelstreep() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><msup><mtext>m</mtext><mn>3</mn></msup><mo>/</mo><mtext>s</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 m^3 / s"#)?;
        return Ok(());
    }

    /// Debiet in m³/s als breuk (mfrac): haakjes om de macht om die af te sluiten voor de "/".
    #[test]
    fn breuk_met_macht_in_teller() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mfrac><msup><mtext>m</mtext><mn>3</mn></msup><mtext>s</mtext></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"3 (m^3)/s"#)?;
        return Ok(());
    }

    /// Getal met km/u als echte breuk, teller en noemer elk in een mi: geen haakjes, wel een spatie na het getal.
    #[test]
    fn breuk_met_mi() -> Result<()> {
        let expr = r#"<math><mrow><mn>50</mn><mfrac><mi>km</mi><mi>u</mi></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"50 km/u"#)?;
        return Ok(());
    }
}


/// Scheikunde: een spatie na een coëfficiënt en voor een toestand komt alleen uit een harde spatie in de bron,
/// want MathCAT kan niet zeker weten of een formule scheikunde is. De harde spatie staat aan het eind van de mn
/// (coëfficiënt) of aan het begin van het openingshaakje (toestand in een mrow).
mod scheikunde_harde_spatie {
    use crate::common::*;
    use anyhow::Result;

    /// Coëfficiënt met een harde spatie aan het eind van de mn: een spatie voor de formule.
    #[test]
    fn coefficient_met_spatie() -> Result<()> {
        let expr = r#"<math><mn>2&#xA0;</mn><mi>CO</mi></math>"#;
        test_braille("Dedicon", expr, r#"2 CO"#)?;
        return Ok(());
    }

    /// Coëfficiënt zonder harde spatie: de formule volgt direct, zoals een variabele na een getal.
    #[test]
    fn coefficient_zonder_spatie() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mi>CO</mi></math>"#;
        test_braille("Dedicon", expr, r#"2CO"#)?;
        return Ok(());
    }

    /// Coëfficiënt met een harde spatie voor een formule die met een index begint.
    #[test]
    fn coefficient_voor_index() -> Result<()> {
        let expr = r#"<math><mn>2&#xA0;</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>"#;
        test_braille("Dedicon", expr, r#"2 H_2 O"#)?;
        return Ok(());
    }

    /// Toestand na een letter, met een harde spatie aan het begin van het openingshaakje: een spatie ervoor.
    #[test]
    fn toestand_na_letter() -> Result<()> {
        let expr = r#"<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mrow><mo>&#xA0;(</mo><mi>l</mi><mo>)</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"H_2 O (l)"#)?;
        return Ok(());
    }

    /// Toestand na een index, met een harde spatie aan het begin van het openingshaakje: een spatie ervoor.
    #[test]
    fn toestand_na_index() -> Result<()> {
        let expr = r#"<math><msub><mi>H</mi><mn>2</mn></msub><mrow><mo>&#xA0;(</mo><mi>g</mi><mo>)</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"H_2 (g)"#)?;
        return Ok(());
    }

    /// Toestand zonder harde spatie: het haakje volgt direct.
    #[test]
    fn toestand_zonder_spatie() -> Result<()> {
        let expr = r#"<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mrow><mo>(</mo><mi>l</mi><mo>)</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"H_2 O(l)"#)?;
        return Ok(());
    }

    /// Reactievergelijking met harde spaties na de coëfficiënten en voor de toestanden.
    #[test]
    fn reactievergelijking() -> Result<()> {
        let expr = r#"<math><mn>2&#xA0;</mn><msub><mi>H</mi><mn>2</mn></msub><mrow><mo>&#xA0;(</mo><mi>g</mi><mo>)</mo></mrow><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mrow><mo>&#xA0;(</mo><mi>g</mi><mo>)</mo></mrow><mo>→</mo><mn>2&#xA0;</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mrow><mo>&#xA0;(</mo><mi>l</mi><mo>)</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"2 H_2 (g) + O_2 (g) --> 2 H_2 O (l)"#)?;
        return Ok(());
    }
}

// Spaties binnen mtext: lopende tekst houdt de spaties uit de bron, ook naast een teken.
mod spaties_in_tekst {
    use crate::common::*;
    use anyhow::Result;

    /// Procentteken met een spatie aan beide kanten.
    #[test]
    fn procentteken() -> Result<()> {
        let expr = r#"<math><mtext>20 % korting</mtext></math>"#;
        test_braille("Dedicon", expr, r#"20 % korting"#)?;
        return Ok(());
    }

    /// Tekst die met een procentteken begint, na een getal: de spatie voor de mtext en de spatie in de tekst.
    #[test]
    fn procentteken_aan_het_begin() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mtext>% van</mtext><mn>50</mn></math>"#;
        test_braille("Dedicon", expr, r#"3 % van 50"#)?;
        return Ok(());
    }

    /// Tekst met een deel tussen haakjes.
    #[test]
    fn haakjes() -> Result<()> {
        let expr = r#"<math><mtext>snelheid (max)</mtext></math>"#;
        test_braille("Dedicon", expr, r#"snelheid (max)"#)?;
        return Ok(());
    }

    /// Ampersand tussen twee woorden.
    #[test]
    fn ampersand() -> Result<()> {
        let expr = r#"<math><mtext>winst &amp; verlies</mtext></math>"#;
        test_braille("Dedicon", expr, r#"winst & verlies"#)?;
        return Ok(());
    }

    /// Plusteken tussen twee woorden.
    #[test]
    fn plusteken() -> Result<()> {
        let expr = r#"<math><mtext>winst + verlies</mtext></math>"#;
        test_braille("Dedicon", expr, r#"winst + verlies"#)?;
        return Ok(());
    }

    /// Slash met spaties voor een woord dat met "gr" begint: het is geen gradenteken, dus de spatie blijft.
    #[test]
    fn slash_voor_gr() -> Result<()> {
        let expr = r#"<math><mtext>prijs / gram</mtext></math>"#;
        test_braille("Dedicon", expr, r#"prijs / gram"#)?;
        return Ok(());
    }
}

// Scheikunde: de punt van een radicaal (een deeltje met een ongepaard elektron) is een gewone punt achter het deeltje.
mod scheikunde_radicaal {
    use crate::common::*;
    use anyhow::Result;

    /// Gewone punt in mo, zoals in de specificatie.
    #[test]
    fn punt_in_mo() -> Result<()> {
        let expr = r#"<math><mi>Cl</mi><mo>.</mo><mo>+</mo><msub><mi>O</mi><mn>3</mn></msub><mo>→</mo><mi>ClO</mi><mo>.</mo><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub></math>"#;
        test_braille("Dedicon", expr, r#"Cl. + O_3 --> ClO. + O_2"#)?;
        return Ok(());
    }

    /// Gewone punt in mi (uit het scheikundeboek): dezelfde uitvoer.
    #[test]
    fn punt_in_mi() -> Result<()> {
        let expr = r#"<math><mi>Cl</mi><mi>.</mi><mo>+</mo><msub><mi>O</mi><mn>3</mn></msub><mo>→</mo><mi>ClO</mi><mi>.</mi><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub></math>"#;
        test_braille("Dedicon", expr, r#"Cl. + O_3 --> ClO. + O_2"#)?;
        return Ok(());
    }

    /// Vangnet: een bolletje (U+2022) geeft ook een punt, met spaties rond de plus erna.
    #[test]
    fn bolletje_in_mo() -> Result<()> {
        let expr = r#"<math><mi>Cl</mi><mo>•</mo><mo>+</mo><msub><mi>O</mi><mn>3</mn></msub><mo>→</mo><mi>ClO</mi><mo>•</mo><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub></math>"#;
        test_braille("Dedicon", expr, r#"Cl. + O_3 --> ClO. + O_2"#)?;
        return Ok(());
    }

    /// Vangnet: een bolletje als bovenindex geeft ook een punt, met "^" zoals elke bovenindex.
    #[test]
    fn bolletje_als_bovenindex() -> Result<()> {
        let expr = r#"<math><msup><mi>Cl</mi><mo>•</mo></msup><mo>+</mo><mi>O</mi></math>"#;
        test_braille("Dedicon", expr, r#"Cl^. + O"#)?;
        return Ok(());
    }
}

// Scheikunde: een binding in een structuurformule is een mo met lspace="0" en rspace="0" en krijgt geen spaties.
// Zonder deze attributen is het teken een gewone operator (min, isgelijk, identiek, dubbele punt) met spaties.
// De formules komen uit het scheikundeboek; daar staan de bindingen nog in een mi.
mod scheikunde_bindingen {
    use crate::common::*;
    use anyhow::Result;

    /// Enkele binding.
    #[test]
    fn enkele_binding() -> Result<()> {
        let expr = r#"<math><mi>H</mi><mo lspace="0" rspace="0">-</mo><mi>H</mi></math>"#;
        test_braille("Dedicon", expr, r#"H-H"#)?;
        return Ok(());
    }

    /// Enkele binding na een index: de binding sluit de index af, dus geen spatie.
    #[test]
    fn enkele_binding_na_index() -> Result<()> {
        let expr = r#"<math><msub><mi>CH</mi><mn>3</mn></msub><mo lspace="0" rspace="0">-</mo><msub><mi>CH</mi><mn>2</mn></msub><mo lspace="0" rspace="0">-</mo><msub><mi>NH</mi><mn>2</mn></msub></math>"#;
        test_braille("Dedicon", expr, r#"CH_3-CH_2-NH_2"#)?;
        return Ok(());
    }

    /// Dubbele binding.
    #[test]
    fn dubbele_binding() -> Result<()> {
        let expr = r#"<math><mi>O</mi><mo lspace="0" rspace="0">=</mo><mi>O</mi></math>"#;
        test_braille("Dedicon", expr, r#"O=O"#)?;
        return Ok(());
    }

    /// Drievoudige binding.
    #[test]
    fn drievoudige_binding() -> Result<()> {
        let expr = r#"<math><mi>N</mi><mo lspace="0" rspace="0">≡</mo><mi>N</mi></math>"#;
        test_braille("Dedicon", expr, r#"N==N"#)?;
        return Ok(());
    }

    /// Enkele en drievoudige bindingen in één formule.
    #[test]
    fn enkele_en_drievoudige_binding() -> Result<()> {
        let expr = r#"<math><msub><mi>CH</mi><mn>3</mn></msub><mo lspace="0" rspace="0">-</mo><mi>C</mi><mo lspace="0" rspace="0">≡</mo><mi>C</mi><mo lspace="0" rspace="0">-</mo><msub><mi>CH</mi><mn>3</mn></msub></math>"#;
        test_braille("Dedicon", expr, r#"CH_3-C==C-CH_3"#)?;
        return Ok(());
    }

    /// Structuurformule tussen haakjes (herhalende eenheid van een polymeer).
    #[test]
    fn bindingen_tussen_haakjes() -> Result<()> {
        let expr = r#"<math><mo>(</mo><mi>N</mi><mo lspace="0" rspace="0">≡</mo><mi>C</mi><mo lspace="0" rspace="0">-</mo><msub><mi>CH</mi><mn>2</mn></msub><mo lspace="0" rspace="0">-</mo><msub><mi>CH</mi><mn>2</mn></msub><mo lspace="0" rspace="0">-</mo><mi>C</mi><mo lspace="0" rspace="0">≡</mo><mi>N</mi><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"(N==C-CH_2-CH_2-C==N)"#)?;
        return Ok(());
    }

    /// Bindend elektronenpaar als dubbele punt, met partiële ladingen.
    #[test]
    fn elektronenpaar() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>H</mi><mprescripts/><none/><mrow><mi>δ</mi><mo>+</mo></mrow></mmultiscripts><mo lspace="0" rspace="0">:</mo><msup><mi>Cl</mi><mrow><mi>δ</mi><mo>-</mo></mrow></msup></math>"#;
        test_braille("Dedicon", expr, r#"^(~d+) H:Cl^(~d-)"#)?;
        return Ok(());
    }

    /// Dezelfde tekens zonder lspace en rspace zijn gewone operatoren: wel spaties.
    #[test]
    fn zonder_attributen() -> Result<()> {
        let expr = r#"<math><mi>H</mi><mo>-</mo><mi>C</mi><mo>≡</mo><mi>C</mi><mo>-</mo><mi>H</mi></math>"#;
        test_braille("Dedicon", expr, r#"H - C == C - H"#)?;
        return Ok(());
    }
}

// Scheikunde: een partiële lading (een atoom dat een klein beetje geladen is) staat in een mrow, met δ in een mi en het
// teken in een mo. Door de mrow is het teken geen optelling of aftrekking, dus er komt geen spatie voor.
mod scheikunde_partiele_lading {
    use crate::common::*;
    use anyhow::Result;

    /// Partiële ladingen in een zin: geen spatie voor het teken, ook als er iets op volgt.
    #[test]
    fn los_in_tekst() -> Result<()> {
        let expr = r#"<math><mrow><mi>δ</mi><mo>+</mo></mrow><mtext>en</mtext><mrow><mi>δ</mi><mo>-</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"~d+ en ~d-"#)?;
        return Ok(());
    }

    /// Partiële lading als bovenindex.
    #[test]
    fn als_bovenindex() -> Result<()> {
        let expr = r#"<math><msup><mi>H</mi><mrow><mi>δ</mi><mo>+</mo></mrow></msup></math>"#;
        test_braille("Dedicon", expr, r#"H^(~d+)"#)?;
        return Ok(());
    }
}
