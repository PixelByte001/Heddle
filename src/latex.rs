//! Turning names and characters into LaTeX.

/// Math-mode spelling of one non-ASCII (or special) character.
fn math_char(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => r"\alpha ", 'β' => r"\beta ", 'γ' => r"\gamma ", 'δ' => r"\delta ", 'ε' => r"\varepsilon ", 'ζ' => r"\zeta ",
        'η' => r"\eta ", 'θ' => r"\theta ", 'ι' => r"\iota ", 'κ' => r"\kappa ", 'λ' => r"\lambda ", 'μ' => r"\mu ", 'ν' => r"\nu ",
        'ξ' => r"\xi ", 'π' => r"\pi ", 'ρ' => r"\rho ", 'σ' => r"\sigma ", 'τ' => r"\tau ", 'υ' => r"\upsilon ", 'φ' => r"\varphi ",
        'ϕ' => r"\phi ", 'χ' => r"\chi ", 'ψ' => r"\psi ", 'ω' => r"\omega ", 'Γ' => r"\Gamma ", 'Δ' => r"\Delta ", 'Θ' => r"\Theta ",
        'Λ' => r"\Lambda ", 'Ξ' => r"\Xi ", 'Π' => r"\Pi ", 'Σ' => r"\Sigma ", 'Φ' => r"\Phi ", 'Ψ' => r"\Psi ", 'Ω' => r"\Omega ",
        'ℕ' => r"\mathbb{N}", 'ℤ' => r"\mathbb{Z}", 'ℚ' => r"\mathbb{Q}", 'ℝ' => r"\mathbb{R}", 'ℂ' => r"\mathbb{C}",
        '₀' => "_{0}", '₁' => "_{1}", '₂' => "_{2}", '₃' => "_{3}", '₄' => "_{4}", '₅' => "_{5}", '₆' => "_{6}", '₇' => "_{7}", '₈' => "_{8}", '₉' => "_{9}",
        '→' => r"\to ", '←' => r"\leftarrow ", '↔' => r"\leftrightarrow ", '∀' => r"\forall ", '∃' => r"\exists ", '∧' => r"\land ",
        '∨' => r"\lor ", '¬' => r"\neg ", '≤' => r"\le ", '≥' => r"\ge ", '≠' => r"\ne ", '∈' => r"\in ", '∉' => r"\notin ",
        '⊆' => r"\subseteq ", '∪' => r"\cup ", '∩' => r"\cap ", '×' => r"\times ", '∘' => r"\circ ", '∑' => r"\sum ", '∏' => r"\prod ",
        '∞' => r"\infty ", '·' => r"\cdot ", '⁻' => "^{-}", '¹' => "^{1}", '²' => "^{2}", '⟨' => r"\langle ", '⟩' => r"\rangle ",
        '≅' => r"\cong ", '≃' => r"\simeq ", '≈' => r"\approx ", '≡' => r"\equiv ", '∅' => r"\varnothing ", '√' => r"\surd ",
        _ => return None,
    })
}

/// Further symbols: subscript and superscript letters, operators, brackets.
fn more_math_char(c: char) -> Option<&'static str> {
    Some(match c {
        'ₐ' => "_{a}", 'ₑ' => "_{e}", 'ₒ' => "_{o}", 'ₓ' => "_{x}", 'ₕ' => "_{h}", 'ₖ' => "_{k}", 'ₗ' => "_{l}", 'ₘ' => "_{m}",
        'ₙ' => "_{n}", 'ₚ' => "_{p}", 'ₛ' => "_{s}", 'ₜ' => "_{t}", 'ᵢ' => "_{i}", 'ⱼ' => "_{j}", 'ᵣ' => "_{r}", 'ᵤ' => "_{u}",
        'ᵥ' => "_{v}", '₊' => "_{+}", '₋' => "_{-}", '⁰' => "^{0}", '³' => "^{3}", '⁴' => "^{4}", '⁵' => "^{5}", '⁶' => "^{6}",
        '⁷' => "^{7}", '⁸' => "^{8}", '⁹' => "^{9}", '⁺' => "^{+}", 'ⁿ' => "^{n}", 'ⁱ' => "^{i}", 'ᵀ' => "^{T}", 'ᵒ' => "^{o}",
        'ᵖ' => "^{p}", 'ᵐ' => "^{m}", 'ᵏ' => "^{k}", 'ˣ' => "^{x}", 'ᵃ' => "^{a}", 'ᵇ' => "^{b}", 'ᶜ' => "^{c}", 'ᵈ' => "^{d}",
        'ℓ' => r"\ell ", '℘' => r"\wp ", '∂' => r"\partial ", '∇' => r"\nabla ", '∫' => r"\int ", '∮' => r"\oint ",
        '⊕' => r"\oplus ", '⊖' => r"\ominus ", '⊗' => r"\otimes ", '⊙' => r"\odot ", '⊥' => r"\bot ", '⊤' => r"\top ",
        '⊔' => r"\sqcup ", '⊓' => r"\sqcap ", '⨆' => r"\bigsqcup ", '⨅' => r"\bigsqcap ", '⋃' => r"\bigcup ", '⋂' => r"\bigcap ",
        '⨁' => r"\bigoplus ", '⨂' => r"\bigotimes ", '↦' => r"\mapsto ", '⇒' => r"\Rightarrow ", '⇐' => r"\Leftarrow ",
        '⇔' => r"\Leftrightarrow ", '⟶' => r"\longrightarrow ", '⟵' => r"\longleftarrow ", '⟹' => r"\Longrightarrow ",
        '⟺' => r"\Longleftrightarrow ", '↪' => r"\hookrightarrow ", '↠' => r"\twoheadrightarrow ", '↑' => r"\uparrow ",
        '↓' => r"\downarrow ", '⇑' => r"\Uparrow ", '⇓' => r"\Downarrow ", '∣' => r"\mid ", '∤' => r"\nmid ", '∥' => r"\parallel ",
        '‖' => r"\Vert ", '≪' => r"\ll ", '≫' => r"\gg ", '≺' => r"\prec ", '≻' => r"\succ ", '≼' => r"\preceq ", '≽' => r"\succeq ",
        '∼' => r"\sim ", '≲' => r"\lesssim ", '≳' => r"\gtrsim ", '⊂' => r"\subset ", '⊃' => r"\supset ", '⊇' => r"\supseteq ",
        '∋' => r"\ni ", '∖' => r"\setminus ", '∙' => r"\bullet ", '•' => r"\bullet ", '±' => r"\pm ", '∓' => r"\mp ",
        '÷' => r"\div ", '⋆' | '★' => r"\star ", '∗' => "*", '⌊' => r"\lfloor ", '⌋' => r"\rfloor ", '⌈' => r"\lceil ",
        '⌉' => r"\rceil ", '⟪' => r"\langle\!\langle ", '⟫' => r"\rangle\!\rangle ", '«' => r"\langle\!\langle ",
        '»' => r"\rangle\!\rangle ", '𝟙' => r"\mathbf{1}", '𝟘' => r"\mathbf{0}", 'ℵ' => r"\aleph ", '∎' => r"\blacksquare ",
        '□' => r"\square ", '◇' => r"\lozenge ", '⊢' => r"\vdash ", '⊨' => r"\models ", '∝' => r"\propto ", '≜' => r"\triangleq ",
        '∠' => r"\angle ", '°' => r"{}^{\circ}", 'ℍ' => r"\mathbb{H}", 'ℙ' => r"\mathbb{P}", '∐' => r"\coprod ", '⋯' => r"\cdots ",
        '…' => r"\ldots ", '−' => "-", '′' => "'", 'ℒ' => r"\mathcal{L}", 'ℱ' => r"\mathcal{F}", 'ℰ' => r"\mathcal{E}",
        'ℳ' => r"\mathcal{M}", 'ℋ' => r"\mathcal{H}", 'ℬ' => r"\mathcal{B}", 'ℛ' => r"\mathcal{R}", 'ℐ' => r"\mathcal{I}",
        'ℭ' => r"\mathfrak{C}", 'ℌ' => r"\mathfrak{H}", 'ℜ' => r"\mathfrak{R}", 'ℨ' => r"\mathfrak{Z}", 'ℑ' => r"\mathfrak{I}",
        'ϵ' => r"\epsilon ", 'ϑ' => r"\vartheta ", 'ϱ' => r"\varrho ", 'ϖ' => r"\varpi ", 'ς' => r"\varsigma ",
        _ => return None,
    })
}

/// The styled Latin letters of Unicode (bold, italic, script, fraktur, double-struck).
fn styled_letter(c: char) -> Option<String> {
    let u = c as u32;
    if !(0x1D400..0x1D6A4).contains(&u) {
        return None;
    }
    let block = (u - 0x1D400) / 52;
    let at = (u - 0x1D400) % 52;
    let letter = char::from(if at < 26 { b'A' + at as u8 } else { b'a' + (at - 26) as u8 });
    let font = match block {
        0 => r"\mathbf",
        1 => r"\mathit",
        2 => r"\boldsymbol",
        3 | 4 => r"\mathcal",
        5 | 7 | 11 => r"\mathfrak",
        6 => r"\mathbb",
        8 => r"\mathsf",
        _ => r"\mathsf",
    };
    // The calligraphic and blackboard fonts have capitals only.
    let font = if at >= 26 && (font == r"\mathcal" || font == r"\mathbb") { r"\mathsf" } else { font };
    Some(format!("{font}{{{letter}}}"))
}

/// Math-mode LaTeX for a character outside ASCII. Unknown characters are shown by code point,
/// so that no input can stop the document from compiling.
fn symbol_for(c: char) -> String {
    if let Some(m) = math_char(c).or_else(|| more_math_char(c)) {
        // An empty group first, so that two scripts in a row stay legal.
        return if m.starts_with('_') || m.starts_with('^') { format!("{{}}{m}") } else { m.to_string() };
    }
    if let Some(s) = styled_letter(c) {
        return s;
    }
    if is_latin_letter(c) {
        return format!(r"\text{{{c}}}");
    }
    format!(r"\text{{[U+{:04X}]}}", c as u32)
}

/// Accented letters that LaTeX reads directly.
fn is_latin_letter(c: char) -> bool {
    matches!(c, 'À'..='Ö' | 'Ø'..='ö' | 'ø'..='ÿ')
}

/// Arbitrary text inside math mode.
pub fn math_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '_' | '#' | '$' | '%' | '&' | '{' | '}' => {
                o.push('\\');
                o.push(c);
            }
            '\\' => o.push_str(r"\backslash "),
            '^' => o.push_str(r"\hat{\ }"),
            '~' => o.push_str(r"\sim "),
            ' ' => o.push_str(r"\ "),
            c if c.is_ascii_graphic() => o.push(c),
            c => o.push_str(&symbol_for(c)),
        }
    }
    o
}

/// Arbitrary text in text mode (used for Lean names in cross references).
pub fn text_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '_' | '#' | '$' | '%' | '&' | '{' | '}' => {
                o.push('\\');
                o.push(c);
            }
            '\\' => o.push_str(r"\textbackslash{}"),
            '^' => o.push_str(r"\textasciicircum{}"),
            '~' => o.push_str(r"\textasciitilde{}"),
            '<' => o.push_str(r"\textless{}"),
            '>' => o.push_str(r"\textgreater{}"),
            '|' => o.push_str(r"\textbar{}"),
            '"' => o.push_str(r"\textquotedbl{}"),
            '-' => o.push_str("-{}"),
            '`' | '\'' => o.push_str(&format!("{c}{{}}")),
            c if c.is_control() => o.push_str(&format!("[U+{:04X}]", c as u32)),
            '.' => o.push_str(r".\allowbreak{}"),
            c if c.is_ascii() || is_latin_letter(c) => o.push(c),
            c => o.push_str(&format!("\\ensuremath{{{}}}", symbol_for(c))),
        }
    }
    o
}

/// A variable name as a mathematician would typeset it: `h1` → h_1, `ih` → ih, `α'` → α'.
pub fn ident(raw: &str) -> String {
    let primes = raw.chars().rev().take_while(|&c| c == '\'').count();
    let base = &raw[..raw.len() - primes];
    let mut parts: Vec<String> = base.split('_').filter(|p| !p.is_empty()).map(String::from).collect();
    if parts.is_empty() {
        parts.push("x".into());
    }
    // Trailing digits become a subscript.
    let first = parts[0].clone();
    let stem = first.trim_end_matches(|c: char| c.is_ascii_digit() || ('₀'..='₉').contains(&c));
    if !stem.is_empty() && stem.len() < first.len() {
        let digits: String = first[stem.len()..].chars().map(|c| if c.is_ascii() { c } else { char::from(b'0' + (c as u32 - '₀' as u32) as u8) }).collect();
        parts[0] = stem.to_string();
        parts.insert(1, digits);
    }
    let one = |p: &str| if p.chars().count() == 1 || p.chars().all(|c| c.is_ascii_digit()) { math_escape(p) } else { format!(r"\mathit{{{}}}", math_escape(p)) };
    // A long snake_case name is a word, not a letter with indices.
    if parts.len() > 2 || parts.len() == 2 && parts[1].chars().count() > 3 {
        return format!(r"\mathit{{{}}}", math_escape(base)) + &"'".repeat(primes);
    }
    let mut s = one(&parts[0]);
    if parts.len() > 1 {
        s += &format!("_{{{}}}", parts[1..].iter().map(|p| one(p)).collect::<Vec<_>>().join(","));
    }
    s + &"'".repeat(primes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_characters_cannot_break_latex() {
        assert_eq!(text_escape("a_b#c"), r"a\_b\#c");
        assert_eq!(math_escape("x_1"), r"x\_1");
        // Unknown characters are shown by code point, never passed through.
        assert!(math_escape("漢").contains("U+6F22"));
        assert!(text_escape("漢").contains("U+6F22"));
    }

    #[test]
    fn identifiers_read_as_variables() {
        assert_eq!(ident("h1"), "h_{1}");
        assert_eq!(ident("α'"), r"\alpha '");
        assert_eq!(ident("very_long_name"), r"\mathit{very\_long\_name}");
    }
}
