// Tests for the Dedicon braille code (Dutch math notation in ASCII): more examples of MathML, with the expected
// linear notation. The notation follows the rules and examples on the Dedicon website (see website.rs for the pages
// per topic). Choices that are not covered by those pages are marked with NOTE.
// Rules: Rules/Braille/Dedicon/

// Dedicon examples: onder en boven
// Constructs under or over an expression that are not accents or large operators (default munder/mover rule).
// NOTE: Dedicon still has to decide on a notation for these; the expected output is provisional.
mod onder_en_boven {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Accolade onder een som: de som krijgt haakjes.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><munder><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>⏟</mo></munder></math>"#;
        test_braille("Dedicon", expr, r#"(a + b)_accoladeOnder"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Accolade boven een som, met een tekst erboven.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mover><mover><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>⏞</mo></mover><mtext>som</mtext></mover></math>"#;
        test_braille("Dedicon", expr, r#"(a + b)^accoladeBoven^som"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Streep onder een variabele.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><munder><mi>x</mi><mo>_</mo></munder></math>"#;
        test_braille("Dedicon", expr, r#"x_-"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Tilde boven een variabele.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mover><mi>x</mi><mo>~</mo></mover><mo>+</mo><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"x^~ + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Iets onder en boven een variabele.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><munderover><mi>A</mi><mn>1</mn><mn>2</mn></munderover></math>"#;
        test_braille("Dedicon", expr, r#"A_1 ^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Tekst boven een isgelijkteken (is per definitie gelijk aan).
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mover><mo>=</mo><mtext>def</mtext></mover><mi>b</mi></math>"#;
        test_braille("Dedicon", expr, r#"a = ^def b"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Label boven een pijl.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mi>A</mi><mover><mo>→</mo><mi>f</mi></mover><mi>B</mi></math>"#;
        test_braille("Dedicon", expr, r#"A-->^f B"#)?;
        return Ok(());
    }
}

// Dedicon examples: samengestelde constructies
// Parentheses and spaces in combinations of fractions, scripts, function names, accents and text.
mod samengestelde_constructies {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Macht van een breuk: de breuk als grondtal krijgt haakjes.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><msup><mfrac><mn>1</mn><mn>2</mn></mfrac><mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"(1/2)^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Macht van een onderindex (genest, geen msubsup): de onderindex krijgt haakjes.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><msup><msub><mi>x</mi><mi>n</mi></msub><mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"(x_n)^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Deelstreep als losse operator tussen twee onderindexen: spaties om de "/", dus geen haakjes om de index.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><msub><mi>u</mi><mi>n</mi></msub><mo>/</mo><msub><mi>v</mi><mi>n</mi></msub></math>"#;
        test_braille("Dedicon", expr, r#"u_n / v_n"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Breuk met een minteken (U+2212) in de teller: geen haakjes.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mo>−</mo><mn>5</mn></mrow><mn>11</mn></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"-5/11"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Breuk met een negatieve variabele in de teller: geen haakjes.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mo>-</mo><mi>x</mi></mrow><mn>2</mn></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"-x/2"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Functienaam direct na een variabele: een spatie ervoor en erna.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mi>sin</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"a sin x"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Functienaam als tekst (mtext): een spatie tussen de naam en het argument.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mtext>sin</mtext><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"sin x"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Streep boven een uitdrukking die al haakjes heeft: geen extra haakjes.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mrow><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo>)</mo></mrow><mo>¯</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-(a + b)"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Streep boven een variabele met het teken ‾ (overline).
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mi>z</mi><mo>‾</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-z"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Streep boven twee variabelen: geen haakjes.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo>¯</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-AB"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Tekst als eerste kind van een geneste rij: de spatie ervoor komt van de rij erboven.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mo>=</mo><mn>1</mn><mrow><mtext>en</mtext><mi>y</mi><mo>=</mo><mn>2</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"x = 1 en y = 2"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Tekst als laatste kind van een geneste rij: de spatie erna komt van de rij erboven.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>1</mn><mtext>en</mtext></mrow><mi>y</mi><mo>=</mo><mn>2</mn></math>"#;
        test_braille("Dedicon", expr, r#"x = 1 en y = 2"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Tekst direct tussen haakjes: geen spaties naast de haakjes.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mi>P</mi><mo>(</mo><mtext>geen rode knikkers</mtext><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"P(geen rode knikkers)"#)?;
        return Ok(());
    }

    /// Voorbeeld 14: Breuk als eerste kind, twee rijen diep: een spatie ervoor komt van de rij erboven.
    #[test]
    fn voorbeeld_14() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mrow><mrow><mfrac><mn>1</mn><mn>3</mn></mfrac><mi>x</mi></mrow><mo>+</mo><mn>1</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"2 1/3 x + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 15: Breuk als laatste kind, twee rijen diep: een spatie erna komt van de rij erboven.
    #[test]
    fn voorbeeld_15() -> Result<()> {
        let expr = r#"<math><mrow><mn>1</mn><mo>+</mo><mrow><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow></mrow><mi>y</mi></math>"#;
        test_braille("Dedicon", expr, r#"1 + x 1/2 y"#)?;
        return Ok(());
    }

    /// Voorbeeld 16: Breuk in een breuk: de breuk in de teller krijgt haakjes.
    #[test]
    fn voorbeeld_16() -> Result<()> {
        let expr = r#"<math><mfrac><mfrac><mn>1</mn><mn>2</mn></mfrac><mn>3</mn></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"(1/2)/3"#)?;
        return Ok(());
    }

    /// Voorbeeld 17: Functienaam direct na een getal: geen spatie ervoor (zoals "2sqrt(25)").
    #[test]
    fn voorbeeld_17() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mi>sin</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"2sin x"#)?;
        return Ok(());
    }

    /// Voorbeeld 18: Logaritme direct na een getal: geen spatie ervoor.
    #[test]
    fn voorbeeld_18() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mi>log</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3log x"#)?;
        return Ok(());
    }

    /// Voorbeeld 19: Tekst met een afkorting: de spatie na de punt blijft staan.
    #[test]
    fn voorbeeld_19() -> Result<()> {
        let expr = r#"<math><mrow><mtext>opp. vloer</mtext><mo>=</mo><mn>12</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"opp. vloer = 12"#)?;
        return Ok(());
    }

    /// Voorbeeld 20: Functienaam voor een Griekse letter: de spatie ertussen blijft staan, ook na een getal.
    #[test]
    fn voorbeeld_20() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mi>α</mi><mo>+</mo><mn>2</mn><mi>sin</mi><mi>β</mi></math>"#;
        test_braille("Dedicon", expr, r#"sin ~a + 2sin ~b"#)?;
        return Ok(());
    }

    /// Voorbeeld 21: Functienaam voor een negatief argument: de spatie ertussen blijft staan.
    #[test]
    fn voorbeeld_21() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mrow><mo>-</mo><mi>x</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"sin -x"#)?;
        return Ok(());
    }

    /// Voorbeeld 22: Breuk in een breuk die al haakjes heeft in de teller (zoals voorbeeld 16): geen extra haakjes.
    #[test]
    fn voorbeeld_22() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mrow><mfenced open="(" close=")"><mfrac><mn>3</mn><mi>x</mi></mfrac></mfenced></mrow><mn>5</mn></mfrac><mo>=</mo><mfrac><mn>1</mn><mn>5</mn></mfrac><mo>⋅</mo><mfrac><mn>3</mn><mi>x</mi></mfrac><mo>=</mo><mfrac><mn>3</mn><mrow><mn>5</mn><mi>x</mi></mrow></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"(3/x)/5 = 1/5 * 3/x = 3/(5x)"#)?;
        return Ok(());
    }

    /// Voorbeeld 23: Breuk in een breuk die al haakjes heeft in de noemer: geen extra haakjes.
    #[test]
    fn voorbeeld_23() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mn>8</mn><mrow><mfenced open="(" close=")"><mrow><mfrac><mn>3</mn><mi>a</mi></mfrac></mrow></mfenced></mrow></mfrac><mo>=</mo><mfrac><mrow><mn>8</mn><mo>⋅</mo><mi>a</mi></mrow><mrow><mfrac><mn>3</mn><mi>a</mi></mfrac><mo>⋅</mo><mi>a</mi></mrow></mfrac><mo>=</mo><mfrac><mrow><mn>8</mn><mi>a</mi></mrow><mn>3</mn></mfrac><mo>=</mo><mfrac><mn>8</mn><mn>3</mn></mfrac><mi>a</mi><mo>=</mo><mn>2</mn><mfrac><mn>2</mn><mn>3</mn></mfrac><mi>a</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"8/(3/a) = (8 * a)/(3/a * a) = 8a/3 = 8/3 a = 2 2/3 a"#)?;
        return Ok(());
    }

    /// Voorbeeld 24: Breuk in de teller van een breuk: die krijgt haakjes; een product in een teller (2x) niet.
    #[test]
    fn voorbeeld_24() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mrow><mfenced open="(" close=")"><mfrac><mrow><mn>2</mn><mi>x</mi></mrow><mn>5</mn></mfrac></mfenced></mrow><mn>3</mn></mfrac><mo>=</mo><mfrac><mrow><mfrac><mrow><mn>2</mn><mi>x</mi></mrow><mn>5</mn></mfrac><mo>⋅</mo><mn>5</mn></mrow><mrow><mn>3</mn><mo>⋅</mo><mn>5</mn></mrow></mfrac><mo>=</mo><mfrac><mrow><mn>2</mn><mi>x</mi></mrow><mrow><mn>15</mn></mrow></mfrac><mo>=</mo><mfrac><mn>2</mn><mrow><mn>15</mn></mrow></mfrac><mi>x</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"(2x/5)/3 = (2x/5 * 5)/(3 * 5) = 2x/15 = 2/15 x"#)?;
        return Ok(());
    }

    /// Voorbeeld 25: Breuken met haakjes in teller en noemer: geen extra haakjes; een product in een noemer krijgt ze
    /// wel, in een teller niet.
    #[test]
    fn voorbeeld_25() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mrow><mfenced open="(" close=")"><mfrac><mi>n</mi><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfrac></mfenced></mrow><mrow><mfenced open="(" close=")"><mfrac><mn>1</mn><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfrac></mfenced></mrow></mfrac><mo>-</mo><mi>n</mi><mo>=</mo><mfrac><mrow><mfrac><mi>n</mi><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfrac><mo>⋅</mo><mfenced open="(" close=")"><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfenced><mfenced open="(" close=")"><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfenced></mrow><mrow><mfrac><mn>1</mn><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfrac><mo>⋅</mo><mfenced open="(" close=")"><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfenced><mfenced open="(" close=")"><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfenced></mrow></mfrac><mo>-</mo><mi>n</mi><mo>=</mo><mfrac><mrow><mi>n</mi><mfenced open="(" close=")"><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfenced></mrow><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfrac><mo>-</mo><mfrac><mrow><mi>n</mi><mfenced open="(" close=")"><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfenced></mrow><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfrac><mo>=</mo><mfrac><mrow><mi>n</mi><mfenced open="(" close=")"><mrow><mi>n</mi><mo>+</mo><mn>2</mn></mrow></mfenced><mo>-</mo><mi>n</mi><mfenced open="(" close=")"><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfenced></mrow><mrow><mi>n</mi><mo>-</mo><mn>2</mn></mrow></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"(n/(n - 2))/(1/(n + 2)) - n = (n/(n - 2) * (n - 2)(n + 2))/(1/(n + 2) * (n - 2)(n + 2)) - n = n(n + 2)/(n - 2) - n(n - 2)/(n - 2) = (n(n + 2) - n(n - 2))/(n - 2)"#)?;
        return Ok(());
    }

    /// Voorbeeld 26: Macht met een samengestelde exponent als teller: de haakjes sluiten de exponent al af,
    /// dus geen extra haakjes om de teller.
    #[test]
    fn voorbeeld_26() -> Result<()> {
        let expr = r#"<math><mfrac><msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup><mn>2</mn></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"x^(n + 1)/2"#)?;
        return Ok(());
    }

    /// Voorbeeld 27: Samengestelde onderindex met exponent: de haakjes sluiten de onderindex al af,
    /// dus geen spatie voor de "^".
    #[test]
    fn voorbeeld_27() -> Result<()> {
        let expr = r#"<math><msubsup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></msubsup></math>"#;
        test_braille("Dedicon", expr, r#"x_(n + 1)^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 28: Min voor een macht voor een deelstreep (mo): spaties om de "/", dus geen haakjes om de macht.
    #[test]
    fn voorbeeld_28() -> Result<()> {
        let expr = r#"<math><mrow><mo>-</mo><msup><mi>a</mi><mi>p</mi></msup><mo>/</mo><mi>q</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"-a^p / q"#)?;
        return Ok(());
    }

    /// Voorbeeld 30: Als voorbeeld 28, maar als breuk: haakjes om de teller.
    #[test]
    fn voorbeeld_30() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mo>-</mo><msup><mi>a</mi><mi>p</mi></msup></mrow><mi>q</mi></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"(-a^p)/q"#)?;
        return Ok(());
    }

    /// Voorbeeld 29: Breuk met een onderindex in de teller en een samengestelde noemer: haakjes om beide,
    /// anders hoort de noemer bij de index (x_(n/(a + b))).
    #[test]
    fn voorbeeld_29() -> Result<()> {
        let expr = r#"<math><mfrac><msub><mi>x</mi><mi>n</mi></msub><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"(x_n)/(a + b)"#)?;
        return Ok(());
    }
}

// Dedicon examples: logica
mod logica {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Niet voor alle.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mo>¬</mo><mo>∀</mo><mi>x</mi><mi>P</mi></math>"#;
        test_braille("Dedicon", expr, r#"nt voor alle x P"#)?;
        return Ok(());
    }
}

// Dedicon examples: omcirkelde operatoren
// NOTE: the circled operators need discussion (see unicode.yaml).
mod omcirkelde_operatoren {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Plusteken, minteken en vermenigvuldigingsteken in een cirkel, met spaties.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mo>⊕</mo><mi>b</mi><mo>⊖</mo><mi>c</mi><mo>⊗</mo><mi>d</mi></math>"#;
        test_braille("Dedicon", expr, r#"a ["+ b ["- c ["* d"#)?;
        return Ok(());
    }
}

// Dedicon examples: pijlen
mod pijlen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Pijl naar boven en beneden, met spaties.
    /// Dedicon's symbol list gave ",ô'"; Dedicon confirmed ",='".
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mo>↕</mo><mi>b</mi></math>"#;
        test_braille("Dedicon", expr, r#"a ,=' b"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Pijl naar rechts boven een pijl naar links (evenwicht), zonder spaties.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>A</mi><mo>⇄</mo><mi>B</mi></math>"#;
        test_braille("Dedicon", expr, r#"A'=,B"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Pijl naar links boven een pijl naar rechts, zonder spaties.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>A</mi><mo>⇆</mo><mi>B</mi></math>"#;
        test_braille("Dedicon", expr, r#"A,='B"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Pijl naar links met dubbele stok, met spaties.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mi>P</mi><mo>⇐</mo><mi>Q</mi></math>"#;
        test_braille("Dedicon", expr, r#"P ,= Q"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Lange pijl naar links met dubbele stok, geschreven als de gewone.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mi>P</mi><mo>⟸</mo><mi>Q</mi></math>"#;
        test_braille("Dedicon", expr, r#"P ,= Q"#)?;
        return Ok(());
    }
}

// Dedicon examples: valuta
mod valuta {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Euroteken voor een bedrag.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>€</mi><mn>700</mn></math>"#;
        test_braille("Dedicon", expr, r#"€700"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Pondteken voor een bedrag.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>£</mi><mn>5</mn></math>"#;
        test_braille("Dedicon", expr, r#"£5"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Yenteken voor een bedrag.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>¥</mi><mn>100</mn></math>"#;
        test_braille("Dedicon", expr, r#"yen100"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Florijnteken voor een bedrag.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mi>ƒ</mi><mn>2,50</mn></math>"#;
        test_braille("Dedicon", expr, r#"f2,50"#)?;
        return Ok(());
    }
}

// Dedicon examples: letters in andere stijlen
// Bold, script and other styles are written as the plain letter; Greek letters get "~" (see unicode-full.yaml).
mod letters_in_andere_stijlen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Vette, schrijf- en vette Griekse letter (mathvariant).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi mathvariant="bold">v</mi><mo>+</mo><mi mathvariant="script">L</mi><mo>+</mo><mi mathvariant="bold">α</mi></math>"#;
        test_braille("Dedicon", expr, r#"v + L + ~a"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Wiskundeletters en -cijfers uit Unicode in de bron (vangnet: de specificatie staat ze niet toe):
    /// vet, cursief, fraktur, dubbel gestreept en een vet cijfer worden de gewone letter of het gewone cijfer.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>𝐯</mi><mo>+</mo><mi>𝑥</mi><mo>+</mo><mi>𝔄</mi><mo>+</mo><mi>𝕂</mi><mo>+</mo><mn>𝟑</mn></math>"#;
        test_braille("Dedicon", expr, r#"v + x + A + K + 3"#)?;
        return Ok(());
    }
}

// Dedicon examples: griekse letters
mod griekse_letters {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Sigma aan het eind van een woord (final sigma), geschreven als sigma.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>ς</mi><mo>+</mo><mi>σ</mi></math>"#;
        test_braille("Dedicon", expr, r#"~s + ~s"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Alle Griekse hoofdletters.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>Α</mi><mo>,</mo><mi>Β</mi><mo>,</mo><mi>Γ</mi><mo>,</mo><mi>Δ</mi><mo>,</mo><mi>Ε</mi><mo>,</mo><mi>Ζ</mi><mo>,</mo><mi>Η</mi><mo>,</mo><mi>Θ</mi><mo>,</mo><mi>Ι</mi><mo>,</mo><mi>Κ</mi><mo>,</mo><mi>Λ</mi><mo>,</mo><mi>Μ</mi><mo>,</mo><mi>Ν</mi><mo>,</mo><mi>Ξ</mi><mo>,</mo><mi>Ο</mi><mo>,</mo><mi>Π</mi><mo>,</mo><mi>Ρ</mi><mo>,</mo><mi>Σ</mi><mo>,</mo><mi>Τ</mi><mo>,</mo><mi>Υ</mi><mo>,</mo><mi>Φ</mi><mo>,</mo><mi>Χ</mi><mo>,</mo><mi>Ψ</mi><mo>,</mo><mi>Ω</mi></math>"#;
        test_braille("Dedicon", expr, r#"~A, ~B, ~G, ~D, ~E, ~Z, ~Û, ~Ô, ~I, ~K, ~L, ~M, ~N, ~X, ~O, ~P, ~R, ~S, ~T, ~U, ~F, ~Ç, ~Y, ~W"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Alle Griekse kleine letters.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>α</mi><mo>,</mo><mi>β</mi><mo>,</mo><mi>γ</mi><mo>,</mo><mi>δ</mi><mo>,</mo><mi>ε</mi><mo>,</mo><mi>ζ</mi><mo>,</mo><mi>η</mi><mo>,</mo><mi>θ</mi><mo>,</mo><mi>ι</mi><mo>,</mo><mi>κ</mi><mo>,</mo><mi>λ</mi><mo>,</mo><mi>μ</mi><mo>,</mo><mi>ν</mi><mo>,</mo><mi>ξ</mi><mo>,</mo><mi>ο</mi><mo>,</mo><mi>π</mi><mo>,</mo><mi>ρ</mi><mo>,</mo><mi>σ</mi><mo>,</mo><mi>τ</mi><mo>,</mo><mi>υ</mi><mo>,</mo><mi>φ</mi><mo>,</mo><mi>χ</mi><mo>,</mo><mi>ψ</mi><mo>,</mo><mi>ω</mi></math>"#;
        test_braille("Dedicon", expr, r#"~a, ~b, ~g, ~d, ~e, ~z, ~û, ~ô, ~i, ~k, ~l, ~m, ~n, ~x, ~o, ~p, ~r, ~s, ~t, ~u, ~f, ~ç, ~y, ~w"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Griekse letter direct na een getal en voor een variabele.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mi>Φ</mi><mo>+</mo><mn>2</mn><mi>π</mi><mi>r</mi></math>"#;
        test_braille("Dedicon", expr, r#"3~F + 2~pr"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Griekse letter na een macht en na een index: een spatie beëindigt de index of exponent.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup><mi>π</mi><mo>+</mo><msub><mi>a</mi><mi>n</mi></msub><mi>α</mi></math>"#;
        test_braille("Dedicon", expr, r#"x^2 ~p + a_n ~a"#)?;
        return Ok(());
    }
}

// Dedicon examples: accenten
// A hat over an expression is written as "{^" before it, like the overbar "{-" and the vector arrow "{-->"
// (Dedicon symbol list: "{^" dakje midden boven).
mod accenten {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Dakje boven een variabele (circumflex accent ^).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mi>x</mi><mo>^</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{^x"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Dakje boven een variabele (modifier letter circumflex ˆ).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mi>x</mi><mo>ˆ</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{^x"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Dakje boven een variabele (combining circumflex U+0302).
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mi>x</mi><mo>&#x302;</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{^x"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Dakje boven een som.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mover accent="true"><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>^</mo></mover><mo>=</mo><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"{^(a + b) = 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Accent als los operatorteken na een lijnstuk.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mrow><mi>ST</mi><mo>'</mo><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"ST' = 5"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Streep boven een variabele na een macht: een spatie beëindigt de exponent.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup><mover accent="true"><mi>z</mi><mo>¯</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"x^2 {-z"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Vectorpijl boven een variabele met index: de index staat onder de pijl, dus haakjes.
    // NOTE: these parentheses still have to be discussed with Dedicon.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mover><msub><mi>F</mi><mi>res</mi></msub><mo>→</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-->(F_res)"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Index bij een variabele met vectorpijl: alleen de variabele staat onder de pijl.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><msub><mover><mi>F</mi><mo>→</mo></mover><mi>res</mi></msub></math>"#;
        test_braille("Dedicon", expr, r#"{-->F_res"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Streep boven een macht (complex geconjugeerde van z^2): haakjes om de macht.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mover><msup><mi>z</mi><mn>2</mn></msup><mo>¯</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-(z^2)"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Streep boven een breuk: haakjes om de breuk.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mover><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>¯</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"{-(a/b)"#)?;
        return Ok(());
    }
}

// Dedicon examples: onbekende elementen
// Elements without a Dedicon rule fall back on the default rules: the content is written as it is, without extra text.
mod onbekende_elementen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Een element met inhoud zonder eigen regel (merror).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><merror><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></merror></math>"#;
        test_braille("Dedicon", expr, r#"2 + x + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Een leeg element zonder eigen regel (mglyph).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mo>+</mo><mglyph src="ster.png" alt="ster"/></math>"#;
        test_braille("Dedicon", expr, r#"a +"#)?;
        return Ok(());
    }
}

// Dedicon examples: menclose
// Dedicon does not use menclose, so there is no notation for it. In MathML from other sources only the content is
// written, except for a bar above or below: MathCAT makes a mover or munder of that.
mod menclose {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Kader (box).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><menclose notation="box"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
        test_braille("Dedicon", expr, r#"2 + x + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Wortelteken (radical).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><menclose notation="radical"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
        test_braille("Dedicon", expr, r#"2 + x + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Streep erboven (top).
    /// MathCAT zet een menclose met alleen een streep erboven om in een mover, dus de streep wordt geschreven.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><menclose notation="top"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
        test_braille("Dedicon", expr, r#"2 + {-(x + 1)"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Doorgestreept (updiagonalstrike).
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><menclose notation="updiagonalstrike"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
        test_braille("Dedicon", expr, r#"2 + x + 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Meerdere notations tegelijk (box circle) en zonder notation.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mo>+</mo><menclose notation="box circle"><menclose><mi>x</mi><mo>+</mo><mn>1</mn></menclose></menclose></math>"#;
        test_braille("Dedicon", expr, r#"2 + x + 1"#)?;
        return Ok(());
    }
}

// Dedicon examples: ms (letterlijke tekst)
mod ms {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Letterlijke tekst met de standaard aanhalingstekens.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mo>=</mo><ms>abc</ms></math>"#;
        test_braille("Dedicon", expr, r#"x = "abc""#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Letterlijke tekst met eigen aanhalingstekens (lquote en rquote).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><ms lquote="'" rquote="'">abc</ms><mo>+</mo><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"'abc' + 1"#)?;
        return Ok(());
    }
}

// Dedicon examples: witruimte (mspace)
// An mspace of at least 0.7em becomes one space; a narrower mspace is ignored.
mod witruimte {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Smalle witruimte (0.3em).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mspace width="0.3em"/><mi>b</mi></math>"#;
        test_braille("Dedicon", expr, r#"ab"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Witruimte van 1em.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>a</mi><mspace width="1em"/><mi>b</mi></math>"#;
        test_braille("Dedicon", expr, r#"a b"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Brede witruimte (2em) tussen twee vergelijkingen.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mo>=</mo><mn>1</mn><mspace width="2em"/><mi>y</mi><mo>=</mo><mn>2</mn></math>"#;
        test_braille("Dedicon", expr, r#"x = 1 y = 2"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Witruimte naast tekst (mtext).
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mo>=</mo><mn>1</mn><mspace width="1em"/><mtext>en</mtext><mspace width="1em"/><mi>y</mi><mo>=</mo><mn>2</mn></math>"#;
        test_braille("Dedicon", expr, r#"x = 1 en y = 2"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Witruimte naast een isgelijkteken.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mspace width="1em"/><mo>=</mo><mspace width="1em"/><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"x = 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Een no-break space aan het eind van een variabele blijft staan.
    /// NOTE: putting a space inside an mi is an undesired practice; how to handle it needs further discussion.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mrow><mi>opp.&#xA0;</mi><mi>I</mi><mo>+</mo><mi>opp.&#xA0;</mi><mi>II</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"opp. I + opp. II"#)?;
        return Ok(());
    }
}

// Dedicon examples: getallen met spaties
// A space (no-break space, normal space or thin mspace) between groups of digits is a thousands separator and becomes a point,
// if the grouping is valid: a first group of 1 to 3 digits, then only groups of exactly 3 digits.
// Otherwise the space stays, as it does after the decimal comma.
// Each example is also tested as a negative number: the minus sign and the number in one mrow.
mod getallen_met_spaties {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Duizendtal met een no-break space.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mn>1&#xA0;000</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1&#xA0;000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Duizendtal met een smalle mspace tussen de cijfergroepen.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>1</mn><mspace width="0.167em"/><mn>000</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1</mn><mspace width="0.167em"/><mn>000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Groot getal met meer groepen.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mn>50&#xA0;000&#xA0;000</mn></math>"#;
        test_braille("Dedicon", expr, r#"50.000.000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>50&#xA0;000&#xA0;000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-50.000.000"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Getal met cijfergroepen en een decimale komma.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>1&#xA0;000,5</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000,5"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1&#xA0;000,5</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000,5"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Ongeldige groep van 2 cijfers.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mn>1&#xA0;00</mn></math>"#;
        test_braille("Dedicon", expr, r#"1 00"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1&#xA0;00</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1 00"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Ongeldige groep in het midden van het getal.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mn>50&#xA0;00&#xA0;000</mn></math>"#;
        test_braille("Dedicon", expr, r#"50 00 000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>50&#xA0;00&#xA0;000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-50 00 000"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Ongeldige eerste groep van 4 cijfers.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mn>1234&#xA0;567</mn></math>"#;
        test_braille("Dedicon", expr, r#"1234 567"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1234&#xA0;567</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1234 567"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Spatie na de decimale komma.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mn>0,123&#xA0;456</mn></math>"#;
        test_braille("Dedicon", expr, r#"0,123 456"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>0,123&#xA0;456</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-0,123 456"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Duizendtal dat al een punt als scheidingsteken heeft: er wordt niets toegevoegd.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mn>1.000</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1.000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Groot getal met punten als scheidingsteken en een decimale komma: er wordt niets toegevoegd.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mn>1.000.000,5</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000.000,5"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1.000.000,5</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000.000,5"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Groot getal met normale spaties tussen de cijfergroepen: ook die worden punten.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mn>1 000 000,5</mn></math>"#;
        test_braille("Dedicon", expr, r#"1.000.000,5"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>1 000 000,5</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-1.000.000,5"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Ongeldige groep met een normale spatie: de spatie blijft staan.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><mn>50 00 000</mn></math>"#;
        test_braille("Dedicon", expr, r#"50 00 000"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>50 00 000</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-50 00 000"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Normale spatie na de decimale komma: de spatie blijft staan.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mn>0,123 456</mn></math>"#;
        test_braille("Dedicon", expr, r#"0,123 456"#)?;
        let negative = r#"<math><mrow><mo>-</mo><mn>0,123 456</mn></mrow></math>"#;
        test_braille("Dedicon", negative, r#"-0,123 456"#)?;
        return Ok(());
    }
}

// Dedicon examples: negatieve getallen
mod negatieve_getallen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Negatief getal aan het begin.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mrow><mo>-</mo><mn>1</mn></mrow><mo>+</mo><mn>4</mn></math>"#;
        test_braille("Dedicon", expr, r#"-1 + 4"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Negatief getal na een plusteken.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>+</mo><mrow><mo>-</mo><mn>2</mn></mrow><mo>=</mo><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"3 + -2 = 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Negatief getal met variabele in het kwadraat.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mrow><mo>-</mo><mn>0,5</mn><msup><mi>x</mi><mn>2</mn></msup></mrow><mo>+</mo><mn>4,5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"y = -0,5x^2 + 4,5"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Negatief decimaal getal met puntjes erachter.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>-16,899...</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"x = -16,899..."#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Min (U+2212) vast aan het getal in de <mn>, na een plusteken: de min wordt "-", zonder spatie ervoor.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>−5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + -5"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Losse <mo>-</mo> na een plusteken, voor een variabele: de min hoort bij de variabele.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mrow><mi>a</mi><mo>+</mo><mo>-</mo><mi>b</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"a + -b"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Losse <mo>-</mo> na een isgelijkteken, voor een variabele: de min hoort bij de variabele.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mo>-</mo><mi>y</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"x = -y"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Minteken vóór een haakje: geen spatie tussen de min en het haakje.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mrow><mo>-</mo><mrow><mo>(</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>)</mo></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"-(a + b)"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Als voorbeeld 8, maar met het wiskundige minteken (U+2212): ook "-", zonder spatie voor het haakje.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mrow><mo>−</mo><mrow><mo>(</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>)</mo></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"-(a + b)"#)?;
        return Ok(());
    }
}

// Dedicon examples: sommen met mingetallen
// In a sum like 4 - -2 the second minus belongs to the number 2. Only the third MathML shows that with an <mrow>;
// the first two are common ways of writing it that do not show it.
mod sommen_met_mingetallen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Fout: twee losse <mo>-</mo>; uit de MathML blijkt niet dat de tweede min bij de 2 hoort.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mn>4</mn><mo>-</mo><mo>-</mo><mn>2</mn><mo>=</mo></math>"#;
        test_braille("Dedicon", expr, r#"4 - -2 ="#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Fout: de min staat in de <mn> (<mn>-2</mn>).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>4</mn><mo>-</mo><mn>-2</mn><mo>=</mo></math>"#;
        test_braille("Dedicon", expr, r#"4 - -2 ="#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Goed: de <mrow> geeft aan dat de min bij de 2 hoort.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mn>4</mn><mo>-</mo><mrow><mo>-</mo><mn>2</mn></mrow><mo>=</mo></math>"#;
        test_braille("Dedicon", expr, r#"4 - -2 ="#)?;
        return Ok(());
    }
}

// Dedicon examples: breuken
mod breuken {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Eenvoudige breuk.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mn>1</mn><mn>10</mn></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1/10"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Breuk met heel getal.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mo>=</mo><mrow><mn>10</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow><mo>-</mo><mrow><mn>1</mn><mfrac><mn>1</mn><mn>3</mn></mfrac><mi>x</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"= 10 1/2 - 1 1/3 x"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Breuk met variabele erachter.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi>y</mi><mo>=</mo><mn>1</mn><mfrac><mn>1</mn><mn>2</mn></mfrac><mi>x</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"y = 1 1/2 x"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Breuk met een negatief getal in de teller.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mo>-</mo><mn>5</mn></mrow><mrow><mn>11</mn></mrow></mfrac><mo>+</mo><mfrac><mn>3</mn><mrow><mn>11</mn></mrow></mfrac><mo>=</mo></math>"#;
        test_braille("Dedicon", expr, r#"-5/11 + 3/11 ="#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Negatieve breuk.
    /// A minus sign before a fraction gets no space ("-16/15"): -(16/15) and (-16)/15 have the same value.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mo>-</mo><mfrac><mrow><mn>16</mn></mrow><mrow><mn>15</mn></mrow></mfrac><mo>=</mo><mrow><mo>-</mo><mn>1</mn></mrow><mfrac><mn>1</mn><mrow><mn>15</mn></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"-16/15 = -1 1/15"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Breuk met een som in de teller.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mo>=</mo><mfrac><mrow><mrow><mo>-</mo><mn>5</mn></mrow><mo>+</mo><mn>3</mn></mrow><mrow><mn>11</mn></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"= (-5 + 3)/11"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Haakjes in de noemer: de hele noemer krijgt haakjes eromheen. De teller xy (twee mi's,
    /// onzichtbare vermenigvuldiging) krijgt geen haakjes (Dedicon: "3x/2"), dezelfde notatie als voorbeeld 8.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mi>x</mi><mi>y</mi></mrow><mrow><mi>x</mi><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"xy/(x(x + y))"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Als voorbeeld 7, maar met xy in één mi in de teller: de teller krijgt geen haakjes.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mfrac><mi>xy</mi><mrow><mi>x</mi><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"xy/(x(x + y))"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Teller met een getal en een variabele (onzichtbare vermenigvuldiging): geen haakjes (Dedicon).
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mn>3</mn><mi>x</mi></mrow><mn>2</mn></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"3x/2"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Breuk voor een absolute waarde: een spatie, net als voor een openingshaakje, zodat de "|" niet bij
    /// de noemer lijkt te horen.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mfrac><mn>1</mn><mn>2</mn></mfrac><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1/2 |x|"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Breuk als argument van een functie: altijd haakjes, zonder spatie na de functienaam.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mo>&#x2061;</mo><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"sin((a + b)/c)"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Breuk voor een macht van een som tussen haakjes (parabool): een spatie voor het haakje.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><mi>y</mi><mo>=</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><msup><mrow><mo>(</mo><mi>x</mi><mo>-</mo><mn>6</mn><mo>)</mo></mrow><mn>2</mn></msup><mo>+</mo><mn>3</mn></math>"#;
        test_braille("Dedicon", expr, r#"y = 1/2 (x - 6)^2 + 3"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Gemengd getal voor een haakje: een spatie na het hele getal en een spatie voor het haakje.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mi>y</mi><mo>=</mo><mn>1</mn><mfrac><mn>1</mn><mn>5</mn></mfrac><mo>(</mo><mi>x</mi><mo>-</mo><mn>1</mn><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"y = 1 1/5 (x - 1)"#)?;
        return Ok(());
    }
}

// Dedicon examples: wortels
mod wortels {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Wortels.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>8</mn><msqrt><mn>3</mn></msqrt><mo>-</mo><msqrt><mn>27</mn></msqrt></mrow></math>"#;
        test_braille("Dedicon", expr, r#"8sqrt(3) - sqrt(27)"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Breuk onder een wortelteken.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><msqrt><mn>1</mn><mfrac><mn>5</mn><mn>11</mn></mfrac></msqrt></mrow></math>"#;
        test_braille("Dedicon", expr, r#"sqrt(1 5/11)"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Wortelteken in de noemer van een breuk.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mn>7</mn><msqrt><mn>6</mn></msqrt></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"7/sqrt(6)"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Heel getal en wortel in de noemer van een breuk.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mn>21</mn><mrow><mn>3</mn><msqrt><mn>2</mn></msqrt></mrow></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"21/(3sqrt(2))"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Derdemachtswortel in de noemer van een breuk.
    /// NOTE: a root has its own parentheses, so it gets no extra parentheses in a fraction, like a square root.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mn>7</mn><mroot><mn>6</mn><mn>3</mn></mroot></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"7/root_3(6)"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Wortel aan het eind van een uitdrukking tussen haakjes.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mrow><mi>x</mi><mrow><mo>(</mo><mrow><mn>6</mn><mo>-</mo><msqrt><mi>x</mi></msqrt></mrow><mo>)</mo></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"x(6 - sqrt(x))"#)?;
        return Ok(());
    }
}

// Dedicon examples: eenheden
mod eenheden {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Vierkante meter.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><msup><mi>m</mi><mrow><mn>2</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"m^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Getal met kubieke centimeter.
    /// NOTE: no space between a number and a unit, as on the Dedicon website (machtsverheffen: "50cm^2", "10m^3"). This
    /// differs from the degree sign, which does get a space ("-14 grC", "30 gr"). Suggestion: mark units in the MathML,
    /// as <mtext> or with attributes on <mi> (mathvariant="normal", class="MathML-unit" or intent=":unit"), so that the
    /// rules can recognize them.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>343</mn><msup><mi>cm</mi><mrow><mn>3</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"343cm^3"#)?;
        return Ok(());
    }
}

// Dedicon examples: machten
mod machten {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Macht van een getal.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><msup><mn>15</mn><mrow><mn>2</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"15^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Macht met negatieve exponent.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mrow><mn>7</mn><mo>×</mo><mrow><msup><mrow><mn>10</mn></mrow><mrow><mn>-5</mn></mrow></msup></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"7 * 10^-5"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Machten bij variabelen.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi>B</mi><mo>=</mo><mn>19</mn><msup><mi>x</mi><mn>6</mn></msup><mo>+</mo><mn>15</mn><msup><mi>x</mi><mn>5</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"B = 19x^6 + 15x^5"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Meer variabelen met machten achter elkaar.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi>C</mi><mo>=</mo><mn>11</mn><msup><mi>p</mi><mn>6</mn></msup><msup><mi>q</mi><mn>3</mn></msup><mo>-</mo><mn>14</mn><msup><mi>p</mi><mn>3</mn></msup><msup><mi>q</mi><mn>5</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"C = 11p^6 q^3 - 14p^3 q^5"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Breuk met machten.
    /// NOTE: the fraction rule only puts parentheses around the part that needs them ("(-5 + 3)/11", "21/(3sqrt(2))");
    /// a superscript is simple, so the denominator b^3 gets none.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mfrac><mrow><mn>3</mn><msup><mi>a</mi><mn>2</mn></msup></mrow><mrow><msup><mi>b</mi><mn>3</mn></msup></mrow></mfrac></mrow></math>"#;
        test_braille("Dedicon", expr, r#"(3a^2)/b^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Macht van een negatief getal tussen haakjes, in een langere berekening. Het minteken voor de breuk
    /// krijgt geen spatie; mfenced met separators="" krijgt geen komma's naast het minteken.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mrow><mi>f</mi><mfenced open="(" close=")" separators=""><mo>-</mo><mn>8</mn></mfenced><mo>=</mo><mo>-</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>⋅</mo><msup><mfenced open="(" close=")" separators=""><mo>-</mo><mn>8</mn></mfenced><mn>2</mn></msup><mo>+</mo><mn>2</mn><mo>⋅</mo><mn>-8</mn><mo>+</mo><mn>1</mn><mo>=</mo><mn>-47</mn></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"f(-8) = -1/2 * (-8)^2 + 2 * -8 + 1 = -47"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Macht van een product met een wortel tussen haakjes.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><msup><mrow><mo>(</mo><mrow><mn>2</mn><msqrt><mn>2</mn></msqrt></mrow><mo>)</mo></mrow><mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"(2sqrt(2))^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Macht van een product tussen haakjes (mfenced met separators=""): geen komma's in het grondtal.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><msup><mfenced open="(" close=")" separators=""><mn>2</mn><msqrt><mn>3</mn></msqrt></mfenced><mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"(2sqrt(3))^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Superscript-cijfer ³ als <mo> na een eenheid: één "^", zoals bij msup.
    /// MathCAT maakt er een msup van.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mn>343</mn><mi>cm</mi><mo>³</mo></math>"#;
        test_braille("Dedicon", expr, r#"343cm^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Superscript-cijfer ³ als <mn> na een getal: één "^". MathCAT maakt er een msup van.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mn>10</mn><mn>³</mn><mo>=</mo><mn>1000</mn></math>"#;
        test_braille("Dedicon", expr, r#"10^3 = 1000"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Samengestelde exponent gevolgd door een variabele: de haakjes sluiten de exponent af, dus geen spatie.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup><mi>y</mi></math>"#;
        test_braille("Dedicon", expr, r#"x^(n + 1)y"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Exponent die een operator is (complex geconjugeerde), gevolgd door een variabele: de spatie die de
    /// exponent afsluit blijft staan.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><msup><mi>z</mi><mo>*</mo></msup><mi>w</mi></math>"#;
        test_braille("Dedicon", expr, r#"z^* w"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Alle superscriptcijfers uit Unicode achter elkaar: samen één exponent.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mtext>x⁰¹²³⁴⁵⁶⁷⁸⁹</mtext></math>"#;
        test_braille("Dedicon", expr, r#"x^0123456789"#)?;
        return Ok(());
    }

    /// Voorbeeld 14: Superscriptmin met twee superscriptcijfers in een mn: samen één exponent, zonder haakjes.
    #[test]
    fn voorbeeld_14() -> Result<()> {
        let expr = r#"<math><mn>10⁻¹²</mn></math>"#;
        test_braille("Dedicon", expr, r#"10^-12"#)?;
        return Ok(());
    }

    /// Voorbeeld 15: Superscriptcijfer met superscriptplus (lading van een ion): haakjes, net als bij msup.
    #[test]
    fn voorbeeld_15() -> Result<()> {
        let expr = r#"<math><mi>Ca²⁺</mi></math>"#;
        test_braille("Dedicon", expr, r#"Ca^(2+)"#)?;
        return Ok(());
    }
}

// Dedicon examples: mmultiscripts
// A superscript before the base is written before it and ended by a space, as in the European logarithm "^10 log 100"
// (see website.rs, module logaritmen). Examples 1-2.
// An mmultiscripts with one pair of scripts after the base is laid out as msubsup (MathML Core, section 3.4.3.1),
// so it gets the same notation as msub/msup/msubsup. Examples 3-8.
// NOTE: canonicalize.rs could convert this specific case (one subscript and one superscript after the base,
// no prescripts) into an msubsup; then the Dedicon rules would not need an extra mmultiscripts condition.
// NOTE: <none/> is not a MathML Core element (W3C Candidate Recommendation, 24 June 2025, section 2.1);
// MathML Core uses an empty <mrow/> for an empty script position. MathCAT treats both the same.
mod mmultiscripts {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Isotoop met massagetal, lege onderindex als <none/>.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>Cl</mi><mprescripts/><none/><mn>35</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"^35 Cl"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Isotoop met massagetal, lege onderindex als <mrow/> (MathML Core): dezelfde notatie.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>Cl</mi><mprescripts/><mrow/><mn>35</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"^35 Cl"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Deelstreep na een onderindex: spaties om de "/", dus geen haakjes om de index.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>x</mi><mi>n</mi><none/></mmultiscripts><mo>/</mo><mi>y</mi></math>"#;
        test_braille("Dedicon", expr, r#"x_n / y"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Breuk met een onderindex in de teller: haakjes om de teller om de index af te sluiten.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mfrac><mmultiscripts><mi>x</mi><mi>n</mi><none/></mmultiscripts><mi>y</mi></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"(x_n)/y"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Macht als grondtal van een macht: haakjes om het grondtal, zoals bij msup.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><msup><mmultiscripts><mi>x</mi><none/><mn>2</mn></mmultiscripts><mn>3</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"(x^2)^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Samengesteld grondtal: haakjes om het grondtal, zoals bij msub.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mn>2</mn><none/></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"(a + b)_2"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Macht als grondtal binnen de mmultiscripts: haakjes om het grondtal, zoals bij msup.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mmultiscripts><msup><mi>x</mi><mn>2</mn></msup><none/><mn>3</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"(x^2)^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Eenheid in een mtext als grondtal, na een getal: een spatie ervoor, zoals bij msup.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mmultiscripts><mtext>cm</mtext><none/><mn>3</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"3 cm^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Onder- en bovenindex vóór het grondtal: een spatie sluit de onderindex af, net als in "A_1 ^2".
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>X</mi><mprescripts/><mn>2</mn><mn>3</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"_2 ^3 X"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Tensor met twee paren indices: eerst alle onderindices, dan alle bovenindices.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>R</mi><mi>i</mi><mi>j</mi><mi>k</mi><mi>l</mi></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"R_ik ^jl"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Tensor met een index van meer dan één teken: die index krijgt haakjes.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>R</mi><mi>i</mi><mi>j</mi><mi>uv</mi><mi>l</mi><mi>k</mi><mi>m</mi></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"R_i(uv)k ^jlm"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Ion met de lading een kolom na de index (msub en msup zonder grondtal): lege plekken vallen weg.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><msub><mi>CO</mi><mn>3</mn></msub><msup><mrow/><mrow><mn>2</mn><mo>-</mo></mrow></msup></math>"#;
        test_braille("Dedicon", expr, r#"CO_3 ^(2-)"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Tensor met alleen lege bovenindices: de rij bovenindices valt weg.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>R</mi><mi>i</mi><none/><mi>k</mi><none/></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"R_ik"#)?;
        return Ok(());
    }

    /// Voorbeeld 14: Twee paren indices vóór het grondtal: dezelfde notatie, met een spatie voor het grondtal.
    #[test]
    fn voorbeeld_14() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>R</mi><mi>i</mi><mi>j</mi><mprescripts/><mi>k</mi><mi>l</mi><mi>m</mi><mi>n</mi></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"_km ^ln R_i ^j"#)?;
        return Ok(());
    }

    /// Voorbeeld 15: Indices vóór het grondtal direct na een getal: een spatie ervoor, anders lijkt het een macht van het getal.
    #[test]
    fn voorbeeld_15() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mmultiscripts><mi>He</mi><mprescripts/><none/><mn>4</mn></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"2 ^4 He"#)?;
        return Ok(());
    }
}

// Dedicon examples: functienaam als index
// A function name that is itself a sub- or superscript is a label, not a function: it gets no spaces ("I_max").
// A function name with its argument in a script keeps its space ("e^(sin x)").
mod functienaam_als_index {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Functienaam als onderindex: geen spatie na de "_".
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><msub><mi>I</mi><mi>max</mi></msub></math>"#;
        test_braille("Dedicon", expr, r#"I_max"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Als voorbeeld 1, maar de functienaam als enige in een <mrow>: dezelfde notatie.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><msub><mi>I</mi><mrow><mi>max</mi></mrow></msub></math>"#;
        test_braille("Dedicon", expr, r#"I_max"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Functienaam als onderindex met een exponent, in een formule (uit het natuurkundeboek, ingekort).
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><msubsup><mi>v</mi><mrow><mi>max</mi></mrow><mn>2</mn></msubsup><mo>=</mo><mn>3,3</mn></math>"#;
        test_braille("Dedicon", expr, r#"v_max ^2 = 3,3"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Functienamen als index in een mmultiscripts met meer dan drie kinderen: geen spaties.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mmultiscripts><mi>E</mi><mi>max</mi><mn>2</mn><mprescripts/><mi>min</mi><none/></mmultiscripts></math>"#;
        test_braille("Dedicon", expr, r#"_min E_max ^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Functienaam met argument in een exponent: de spatie na de functienaam blijft.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><msup><mi>e</mi><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></msup></math>"#;
        test_braille("Dedicon", expr, r#"e^(sin x)"#)?;
        return Ok(());
    }
}

// Dedicon examples: meetkunde
mod meetkunde {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Driehoekteken.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi mathvariant="normal">∆ABC</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"drieh ABC"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Hoekteken, met een invulplaats voor het gradenteken.
    /// NOTE: the website has "...gr"; the space before "gr" is a deliberate choice, as after a number ("30 gr").
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi mathvariant="normal">∠A</mi><mo>=</mo><mo>...</mo><mrow><mo>°</mo></mrow></mrow></math>"#;
        test_braille("Dedicon", expr, r#"hoek A = ... gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Hoekteken en gradenteken als losse operatortekens.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mrow><mo>∠</mo><mi>O</mi><mo>=</mo><mn>90</mn><mo>°</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"hoek O = 90 gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Driehoekteken als los operatorteken, met een breuk en een afkorting.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mrow><mo>∆</mo><mi>AEZ</mi><mo>=</mo><mfrac><mn>1</mn><mn>6</mn></mfrac><mo>⋅</mo><mtext>opp.</mtext><mo>∆</mo><mi>ABC</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"drieh AEZ = 1/6 * opp. drieh ABC"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Hoekteken voor een Griekse letter: de spatie ertussen blijft staan.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mo>∠</mo><mi>α</mi></math>"#;
        test_braille("Dedicon", expr, r#"hoek ~a"#)?;
        return Ok(());
    }
}

// Dedicon examples: gradenteken
mod gradenteken {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Negatieve temperatuur in graden Celsius.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mo>-</mo><mn>14</mn><mo>°</mo><mi>C</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"-14 grC"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Temperatuur in graden Celsius.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>8</mn><mo>°</mo><mi>C</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"8 grC"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Hoek in graden.
    /// NOTE: a space between the number and the degree sign, as for temperatures ("-14 grC").
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mn>30</mn><mo>°</mo></math>"#;
        test_braille("Dedicon", expr, r#"30 gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Hoek in graden, met het gradenteken als bovenindex.
    /// NOTE: the same output as with <mo>°</mo>.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><msup><mn>30</mn><mo>°</mo></msup></math>"#;
        test_braille("Dedicon", expr, r#"30 gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Hoek in graden tussen haakjes, na een weggelaten linkerlid: geen spatie na het openingshaakje.
    /// NOTE: never a space directly after an opening bracket or before a closing bracket (confirmed).
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mfenced open="(" close=")" separators=""><mo>=</mo><mn>90</mn><mo>°</mo></mfenced></math>"#;
        test_braille("Dedicon", expr, r#"(= 90 gr)"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Hoek in graden, met het gradenteken als eenheid in mtext: dezelfde uitvoer als met mo.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mn>30</mn><mtext>°</mtext></math>"#;
        test_braille("Dedicon", expr, r#"30 gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Temperatuur met °C als eenheid in één mtext.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mn>30</mn><mtext>°C</mtext></math>"#;
        test_braille("Dedicon", expr, r#"30 grC"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Gradenteken na een letter: ook een spatie ervoor.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mi>x</mi><mtext>°</mtext></math>"#;
        test_braille("Dedicon", expr, r#"x gr"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Gradenteken gevolgd door een letter: een spatie erna.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mtext>°</mtext><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3 gr x"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Gradenteken in mo gevolgd door een letter: dezelfde uitvoer als met mtext.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>°</mo><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3 gr x"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Graden, minuten en seconden: een spatie tussen de delen.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mn>30</mn><mtext>°</mtext><mn>15</mn><mo>′</mo><mn>20</mn><mo>″</mo></math>"#;
        test_braille("Dedicon", expr, r#"30 gr 15' 20""#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Geen extra spatie voor een komma of sluithaakje.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><mo>(</mo><mn>30</mn><mtext>°</mtext><mo>,</mo><mn>60</mn><mtext>°</mtext><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"(30 gr, 60 gr)"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Losse deelstreep (mo) tussen twee eenheden: spaties om de "/".
    /// NOTE: volgens de specificatie hoort de eenheid als geheel in één mtext, zie voorbeeld 15.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mn>5</mn><mtext>J</mtext><mo>/</mo><mtext>°C</mtext></math>"#;
        test_braille("Dedicon", expr, r#"5 J / grC"#)?;
        return Ok(());
    }

    /// Voorbeeld 14: Accent bij een afgeleide: geen spatie erna, anders dan bij minuten.
    #[test]
    fn voorbeeld_14() -> Result<()> {
        let expr = r#"<math><msup><mi>f</mi><mo>′</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"f'(x)"#)?;
        return Ok(());
    }

    /// Voorbeeld 15: Samengestelde eenheid met een gradenteken in één mtext: geen spatie na de "/".
    #[test]
    fn voorbeeld_15() -> Result<()> {
        let expr = r#"<math><mn>5</mn><mtext>J/°C</mtext></math>"#;
        test_braille("Dedicon", expr, r#"5 J/grC"#)?;
        return Ok(());
    }
}

// Dedicon examples: relatietekens
mod relatietekens {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Is ongeveer.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mo>≈</mo></math>"#;
        test_braille("Dedicon", expr, r#"=ong"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Is niet.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>0,417</mn><mo>≠</mo><mn>0,464</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"0,417 =niet 0,464"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Komt overeen met.
    /// NOTE: "1 cm" gets a space because the unit is an <mtext>. "200N" gets none: there is no space between a number
    /// and a unit written as <mi>, as on the Dedicon website (machtsverheffen: "50cm^2", "10m^3"). This differs from
    /// the degree sign, which does get a space ("-14 grC", "30 gr"). Suggestion: mark units in the MathML, as <mtext>
    /// or with attributes on <mi> (mathvariant="normal", class="MathML-unit" or intent=":unit"), so that the rules can
    /// recognize them.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mrow><mn>1</mn><mtext>cm</mtext><mo>≙</mo><mn>200</mn><mi>N</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1 cm =^ 200N"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Dubbele pijl.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mo>⇔</mo></math>"#;
        test_braille("Dedicon", expr, r#"<=>"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Groter of gelijk aan.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi>x</mi><mo>≥</mo><mn>4</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"x >= 4"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Groter of gelijk aan, met een andere variabele.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mi>y</mi><mo>≥</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"y >= 5"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Evenredig met: "=ev", met spaties eromheen zoals bij de andere relatietekens.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mrow><mi>F</mi><mo>∝</mo><mi>m</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"F =ev m"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Identiek aan: "==", met spaties eromheen zoals bij de andere relatietekens.
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mrow><mi>a</mi><mo>≡</mo><mi>b</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"a == b"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Drievoudige binding in een structuurformule, met de bindingen in een mo zonder ruimte eromheen: geen spaties
    /// (uit het scheikundeboek). Zie ook spacing.rs, module scheikunde_bindingen.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mi>H</mi><mo lspace="0" rspace="0">-</mo><mi>C</mi><mo lspace="0" rspace="0">≡</mo><mi>C</mi><mo lspace="0" rspace="0">-</mo><mi>H</mi></math>"#;
        test_braille("Dedicon", expr, r#"H-C==C-H"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Deelt (U+2223): een verticale streep, met spaties eromheen zoals bij de andere relatietekens.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>∣</mo><mn>12</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 | 12"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Relatieteken aan het begin (linkerlid staat in de tekst, scheikundeboek): een spatie erna, net als bij "=".
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mo>&lt;</mo><mn>20</mn><mo>°</mo><mi>C</mi></math>"#;
        test_braille("Dedicon", expr, r#"< 20 grC"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Maalteken aan het begin, als stap "vermenigvuldig met 3 en trek er 1 af": een spatie erna,
    /// net als bij een relatieteken.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math display="inline"><mo>×</mo><mn>3</mn><mo>-</mo><mn>1</mn></math>"#;
        test_braille("Dedicon", expr, r#"* 3 - 1"#)?;
        return Ok(());
    }

    /// Voorbeeld 13: Maalpunt aan het begin, als stap "vermenigvuldig met 1000": een spatie erna.
    #[test]
    fn voorbeeld_13() -> Result<()> {
        let expr = r#"<math><mo>⋅</mo><mn>1000</mn></math>"#;
        test_braille("Dedicon", expr, r#"* 1000"#)?;
        return Ok(());
    }

    /// Voorbeeld 14: Min aan het begin blijft vast aan het getal, want "-3" kan ook een negatief getal zijn.
    #[test]
    fn voorbeeld_14() -> Result<()> {
        let expr = r#"<math><mo>-</mo><mn>3</mn></math>"#;
        test_braille("Dedicon", expr, r#"-3"#)?;
        return Ok(());
    }

    /// Voorbeeld 15: Deelstreep aan het begin, als stap "deel door 3": een spatie erna, net als bij een maalteken.
    #[test]
    fn voorbeeld_15() -> Result<()> {
        let expr = r#"<math><mo>/</mo><mn>3</mn></math>"#;
        test_braille("Dedicon", expr, r#"/ 3"#)?;
        return Ok(());
    }

    /// Voorbeeld 16: Dubbele punt aan het begin, als stap "deel door 3": een spatie erna.
    #[test]
    fn voorbeeld_16() -> Result<()> {
        let expr = r#"<math><mo>:</mo><mn>3</mn></math>"#;
        test_braille("Dedicon", expr, r#": 3"#)?;
        return Ok(());
    }
}

// Dedicon examples: spaties bij haakjes en komma's
// Directly after an opening bracket and before a closing bracket there is never a space.
// Before a comma there is no space, also not after a script that ends in an operator (a charge).
// The comma at the start of a Dedicon symbol keeps its space: "P ,= Q" (see module logica).
mod spaties_bij_haakjes_en_kommas {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Temperatuur in graden Celsius tussen haakjes: geen spatie na het openingshaakje (uit het scheikundeboek).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>T</mi><mrow><mo>(</mo><mo>°</mo><mi>C</mi><mo>)</mo></mrow><mo>=</mo><mi>T</mi><mo>(</mo><mi>K</mi><mo>)</mo><mo>-</mo><mn>273</mn></math>"#;
        test_braille("Dedicon", expr, r#"T(grC) = T(K) - 273"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Ion met een lading tussen vierkante haken: geen spatie voor het sluithaakje (uit het scheikundeboek).
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mo>[</mo><msub><mi>HCO</mi><mn>3</mn></msub><msup><mrow/><mo>-</mo></msup><mo>]</mo></math>"#;
        test_braille("Dedicon", expr, r#"[HCO_3^-]"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Ionen met een lading, gescheiden door een komma: geen spatie voor de komma (uit het scheikundeboek).
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><msup><mi>Au</mi><mrow><mo>+</mo></mrow></msup><mo>,</mo><msup><mi>Au</mi><mrow><mn>3</mn><mrow><mo>+</mo></mrow></mrow></msup></math>"#;
        test_braille("Dedicon", expr, r#"Au^+, Au^(3+)"#)?;
        return Ok(());
    }
}

// Dedicon examples: spatie tussen getal en eenheid
// The same units as elsewhere ("343cm^3", "200N", "50cm^2", "10m^3"), but with a space in the MathML:
// A: an mspace of 1em between the number and the unit; B: a no-break space (U+00A0) after the number.
// Both put a space between the number and the unit in the output.
mod spatie_tussen_getal_en_eenheid {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1A: Getal met kubieke centimeter, met mspace.
    #[test]
    fn voorbeeld_01a() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>343</mn><mspace width="1em"/><msup><mi>cm</mi><mrow><mn>3</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"343 cm^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 1B: Getal met kubieke centimeter, met een no-break space.
    #[test]
    fn voorbeeld_01b() -> Result<()> {
        let expr = r#"<math display="inline"><mrow><mn>343&#xA0;</mn><msup><mi>cm</mi><mrow><mn>3</mn></mrow></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"343 cm^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 2A: Komt overeen met, met mspace voor de eenheid N.
    #[test]
    fn voorbeeld_02a() -> Result<()> {
        let expr = r#"<math><mrow><mn>1</mn><mtext>cm</mtext><mo>≙</mo><mn>200</mn><mspace width="1em"/><mi>N</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1 cm =^ 200 N"#)?;
        return Ok(());
    }

    /// Voorbeeld 2B: Komt overeen met, met een no-break space voor de eenheid N.
    #[test]
    fn voorbeeld_02b() -> Result<()> {
        let expr = r#"<math><mrow><mn>1</mn><mtext>cm</mtext><mo>≙</mo><mn>200&#xA0;</mn><mi>N</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1 cm =^ 200 N"#)?;
        return Ok(());
    }

    /// Voorbeeld 3A: Vierkante centimeter, met mspace.
    #[test]
    fn voorbeeld_03a() -> Result<()> {
        let expr = r#"<math display="block"><mn>50</mn><mspace width="1em"/><msup><mi>cm</mi> <mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"50 cm^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 3B: Vierkante centimeter, met een no-break space.
    #[test]
    fn voorbeeld_03b() -> Result<()> {
        let expr = r#"<math display="block"><mn>50&#xA0;</mn> <msup><mi>cm</mi> <mn>2</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"50 cm^2"#)?;
        return Ok(());
    }

    /// Voorbeeld 4A: Kubieke meter, met mspace.
    #[test]
    fn voorbeeld_04a() -> Result<()> {
        let expr = r#"<math display="block"><mn>10</mn><mspace width="1em"/><msup><mi>m</mi> <mn>3</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"10 m^3"#)?;
        return Ok(());
    }

    /// Voorbeeld 4B: Kubieke meter, met een no-break space.
    #[test]
    fn voorbeeld_04b() -> Result<()> {
        let expr = r#"<math display="block"><mn>10&#xA0;</mn> <msup><mi>m</mi> <mn>3</mn></msup></math>"#;
        test_braille("Dedicon", expr, r#"10 m^3"#)?;
        return Ok(());
    }
}

// Dedicon examples: statistiek
mod statistiek {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Steekproefgemiddelde (X met streepje erboven).
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mrow><mover accent="true"><mi>X</mi><mo stretchy="true">-</mo></mover></mrow></math>"#;
        test_braille("Dedicon", expr, r#"{-X"#)?;
        return Ok(());
    }
}

// Dedicon rule: een spatie na een functienaam, tenzij er haakjes volgen
mod functienamen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Functienaam met ronde haakjes: geen spatie.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"sin(x)"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Functienaam met accolades: ook geen spatie.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mi>max</mi><mo>{</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>}</mo></math>"#;
        test_braille("Dedicon", expr, r#"max{a, b}"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Functienaam voor een vector: wel een spatie, want de accolade hoort bij de pijl.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mover><mi>x</mi><mo>→</mo></mover></math>"#;
        test_braille("Dedicon", expr, r#"sin {-->x"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Functie na een functie met argument: een spatie ertussen.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mi>sin</mi><mi>x</mi><mi>cos</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"2sin x cos x"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Functie na een argument tussen haakjes: geen spatie.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mi>sin</mi><mo>(</mo><mi>x</mi><mo>)</mo><mi>cos</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"sin(x)cos(x)"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Functienamen met een macht: dezelfde spaties als zonder macht.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><msup><mi>sin</mi><mn>2</mn></msup><mi>x</mi><msup><mi>cos</mi><mn>2</mn></msup><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"sin^2 x cos^2 x"#)?;
        return Ok(());
    }

    /// Voorbeeld 7: Functienaam met een index na een variabele: een spatie ervoor.
    #[test]
    fn voorbeeld_07() -> Result<()> {
        let expr = r#"<math><mi>a</mi><msub><mi>log</mi><mn>2</mn></msub><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"a log_2 x"#)?;
        return Ok(());
    }

    /// Voorbeeld 8: Functienaam na een variabele met een min ervoor: een spatie, dus niet "-asin x".
    #[test]
    fn voorbeeld_08() -> Result<()> {
        let expr = r#"<math><mo>-</mo><mi>a</mi><mi>sin</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"-a sin x"#)?;
        return Ok(());
    }

    /// Voorbeeld 9: Inverse hyperbolische functie: een spatie voor het argument.
    #[test]
    fn voorbeeld_09() -> Result<()> {
        let expr = r#"<math><mi>arcsinh</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"arcsinh x"#)?;
        return Ok(());
    }

    /// Voorbeeld 10: Functienaam voor een vierkant haakje (pOH, uit het scheikundeboek): geen spatie, net als voor "(".
    /// In het boek staat na de functienaam nog een <mo> met alleen een harde spatie; dat staat de specificatie niet toe.
    #[test]
    fn voorbeeld_10() -> Result<()> {
        let expr = r#"<math><mi>pOH</mi><mo>=</mo><mo>-</mo><mi>log</mi><mrow><mo>[</mo><msup><mi>OH</mi><mo>-</mo></msup><mo>]</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"pOH = -log[OH^-]"#)?;
        return Ok(());
    }

    /// Voorbeeld 11: Functienaam met een harde spatie erachter, voor een haakje: de harde spatie blijft staan.
    #[test]
    fn voorbeeld_11() -> Result<()> {
        let expr = r#"<math><mi>pOH</mi><mo>=</mo><mo>-</mo><mi>log&#xA0;</mi><mrow><mo>[</mo><msup><mi>OH</mi><mo>-</mo></msup><mo>]</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"pOH = -log [OH^-]"#)?;
        return Ok(());
    }

    /// Voorbeeld 12: Functienaam met een harde spatie erachter, na een variabele: ook een spatie ervoor.
    #[test]
    fn voorbeeld_12() -> Result<()> {
        let expr = r#"<math><mn>2</mn><mi>a</mi><mi>log&#xA0;</mi><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"2a log x"#)?;
        return Ok(());
    }
}

// Dedicon examples: faculteit
mod faculteit {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Faculteit gevolgd door een letter: een spatie erna.
    /// MathCAT leest dit als 3 maal (! x); de uitvoer moet toch een faculteit zijn.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>!</mo><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3! x"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Product van faculteiten.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>!</mo><mn>4</mn><mo>!</mo></math>"#;
        test_braille("Dedicon", expr, r#"3! 4!"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Faculteit voor een haakje: ook een spatie.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mi>n</mi><mo>!</mo><mo>(</mo><mi>n</mi><mo>-</mo><mn>1</mn><mo>)</mo><mo>!</mo></math>"#;
        test_braille("Dedicon", expr, r#"n! (n - 1)!"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Faculteit naast een deelteken: spaties om de "/".
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>5</mn><mo>!</mo><mo>/</mo><mn>3</mn><mo>!</mo></math>"#;
        test_braille("Dedicon", expr, r#"5! / 3!"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Dubbele faculteit: geen spatie tussen de uitroeptekens.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mi>n</mi><mo>!</mo><mo>!</mo><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"n!! x"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Als voorbeeld 4, maar als breuk: haakjes om de teller en de noemer.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mfrac><mrow><mn>5</mn><mo>!</mo></mrow><mrow><mn>3</mn><mo>!</mo></mrow></mfrac></math>"#;
        test_braille("Dedicon", expr, r#"(5!)/(3!)"#)?;
        return Ok(());
    }
}

// Dedicon examples: procenten
mod procenten {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Verschil van twee percentages: spaties rond de min, zoals bij andere getallen.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mrow><mn>100</mn><mo>%</mo><mo>-</mo><mn>7</mn><mo>%</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"100% - 7%"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Procentteken gevolgd door een letter: een spatie erna.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>%</mo><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3% x"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Procentteken in mtext: MathCAT maakt er een mo van, dus dezelfde uitvoer.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mtext>%</mtext><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3% x"#)?;
        return Ok(());
    }

    /// Voorbeeld 4: Procentteken voor een haakje: ook een spatie.
    #[test]
    fn voorbeeld_04() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>%</mo><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo>)</mo></math>"#;
        test_braille("Dedicon", expr, r#"3% (a + b)"#)?;
        return Ok(());
    }

    /// Voorbeeld 5: Promilleteken: een spatie ervoor, en erna als er een letter volgt.
    #[test]
    fn voorbeeld_05() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>‰</mo><mi>x</mi></math>"#;
        test_braille("Dedicon", expr, r#"3 %% x"#)?;
        return Ok(());
    }

    /// Voorbeeld 6: Promilleteken voor een komma: geen spatie ertussen.
    #[test]
    fn voorbeeld_06() -> Result<()> {
        let expr = r#"<math><mn>3</mn><mo>‰</mo><mo>,</mo><mn>2</mn><mo>‰</mo></math>"#;
        test_braille("Dedicon", expr, r#"3 %%, 2 %%"#)?;
        return Ok(());
    }
}

// Dedicon examples: stelsels van vergelijkingen
mod stelsels_vergelijkingen {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Stelsel van twee vergelijkingen met een accolade: de vergelijkingen gescheiden door ";".
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>380</mn></mtd></mtr><mtr><mtd><mn>11,5</mn><mi>x</mi><mo>+</mo><mn>17,25</mn><mi>y</mi><mo>=</mo><mn>5865</mn></mtd></mtr></mtable></mrow></math>"#;
        test_braille("Dedicon", expr, r#"{x + y = 380; 11,5x + 17,25y = 5865"#)?;
        return Ok(());
    }
}

// Dedicon examples: som en product
// The sum and product signs are "~S" and "~P" (confirmed by Dedicon); with limits see website.rs, module som_en_product.
mod som_en_product {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Sommatieteken zonder grenzen: "~S", direct gevolgd door de term.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mo>∑</mo><msub><mi>x</mi><mi>i</mi></msub></math>"#;
        test_braille("Dedicon", expr, r#"~Sx_i"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Productteken zonder grenzen: "~P", direct gevolgd door de factor.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mo>∏</mo><msub><mi>x</mi><mi>i</mi></msub></math>"#;
        test_braille("Dedicon", expr, r#"~Px_i"#)?;
        return Ok(());
    }

    /// Voorbeeld 3: Sommatieteken en term in een mstyle (displaystyle): de mstyle heeft geen invloed op de notatie.
    #[test]
    fn voorbeeld_03() -> Result<()> {
        let expr = r#"<math><mstyle displaystyle="true"><mo>∑</mo><mi>W</mi></mstyle><mo>=</mo><mn>0</mn></math>"#;
        test_braille("Dedicon", expr, r#"~SW = 0"#)?;
        return Ok(());
    }
}

// Dedicon examples: weglatingstekens
// All ellipses are written as three dots: "..." (confirmed by Dedicon); in a matrix see website.rs, module matrices.
mod weglatingstekens {
    use crate::common::*;
    use anyhow::Result;

    /// Voorbeeld 1: Opsomming met een weglatingsteken (U+2026) in een mi: drie punten, met komma's eromheen.
    #[test]
    fn voorbeeld_01() -> Result<()> {
        let expr = r#"<math><mrow><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mi>…</mi><mo>,</mo><mi>n</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"1, 2, ..., n"#)?;
        return Ok(());
    }

    /// Voorbeeld 2: Som met een weglatingsteken op middenhoogte (U+22EF) in een mo: drie punten, met spaties rond de plustekens.
    #[test]
    fn voorbeeld_02() -> Result<()> {
        let expr = r#"<math><mrow><msub><mi>a</mi><mn>1</mn></msub><mo>+</mo><mo>⋯</mo><mo>+</mo><msub><mi>a</mi><mi>n</mi></msub></mrow></math>"#;
        test_braille("Dedicon", expr, r#"a_1 + ... + a_n"#)?;
        return Ok(());
    }
}

// Dedicon examples: invulvelden
// A blank to fill in is written as three dots, in an mi, mo or mtext, either as three full stops ("...")
// or as the ellipsis character U+2026 ("…"). It is an operand like a number: the operators around it keep their spaces.
// NOTE: needs discussion: should blanks be marked with MathML 4 intent (e.g. intent=":blank"), so that they can be
//   told apart from an ellipsis and get their own notation?
mod invulvelden {
    use crate::common::*;
    use anyhow::Result;

    /// Invulveld met drie punten "..." in een mi, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mi>...</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mi, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mi>...</mi><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mi, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_links() -> Result<()> {
        let expr = r#"<math><mrow><mi>...</mi><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mo, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mo>...</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mo, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mo>...</mo><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mo, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_links() -> Result<()> {
        let expr = r#"<math><mrow><mo>...</mo><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mtext, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mtext>...</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mtext, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mtext>...</mtext><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met drie punten "..." in een mtext, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_links() -> Result<()> {
        let expr = r#"<math><mrow><mtext>...</mtext><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mi, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_ellips_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mi>…</mi></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mi, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_ellips_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mi>…</mi><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mi, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mi_ellips_links() -> Result<()> {
        let expr = r#"<math><mrow><mi>…</mi><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mo, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_ellips_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mo>…</mo></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mo, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_ellips_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mo>…</mo><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mo, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mo_ellips_links() -> Result<()> {
        let expr = r#"<math><mrow><mo>…</mo><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mtext, op de plaats van de uitkomst: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_ellips_rechts() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mn>2</mn><mo>=</mo><mtext>…</mtext></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + 2 = ..."#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mtext, op de plaats van de tweede term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_ellips_midden() -> Result<()> {
        let expr = r#"<math><mrow><mn>3</mn><mo>+</mo><mtext>…</mtext><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"3 + ... = 5"#)?;
        return Ok(());
    }

    /// Invulveld met het weglatingsteken "…" (U+2026) in een mtext, op de plaats van de eerste term: de operatoren eromheen houden hun spaties.
    #[test]
    fn mtext_ellips_links() -> Result<()> {
        let expr = r#"<math><mrow><mtext>…</mtext><mo>+</mo><mn>2</mn><mo>=</mo><mn>5</mn></mrow></math>"#;
        test_braille("Dedicon", expr, r#"... + 2 = 5"#)?;
        return Ok(());
    }

    /// Invulveld in een mo, direct voor een eenheid in een mtext (scheikundeboek): het invulveld zelf krijgt geen spaties, de eenheid wel.
    #[test]
    fn mo_voor_eenheid() -> Result<()> {
        let expr = r#"<math><mrow><mn>35,4</mn><mtext>L</mtext><mo>=</mo><mo>...</mo><msup><mtext>m</mtext><mn>3</mn></msup></mrow></math>"#;
        test_braille("Dedicon", expr, r#"35,4 L = ... m^3"#)?;
        return Ok(());
    }
}
