#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod area;
mod conv;
mod date;
mod engine;
mod expr;
mod grafico;
mod moeda;
mod num;
mod prog;
mod sci;

use std::cell::RefCell;
use std::rc::Rc;

use chrono::NaiveDate;
use engine::{format_number, Calc, History};
use slint::platform::Key;
use slint::{ModelRc, SharedString, VecModel};

slint::include_modules!();

const APP: &str = "calculadora";
const CONV_BASE: i32 = 10;

struct DateState {
    mode: i32,
    from: NaiveDate,
    to: NaiveDate,
    start: NaiveDate,
    amounts: [u32; 3],
    subtract: bool,
}

struct State {
    mode: i32,
    std: Calc,
    sci: sci::Sci,
    prog: prog::Prog,
    date: DateState,
    conv: conv::Conv,
    cotacoes: moeda::Cotacoes,
    /// Moedas escolhidas por último (de, para).
    moedas: [usize; 2],
    graf: grafico::Ajustes,
}

fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

impl State {
    fn new() -> Self {
        let t = today();
        State {
            mode: 0,
            std: Calc::new(),
            sci: sci::Sci::new(),
            prog: prog::Prog::new(),
            date: DateState { mode: 0, from: t, to: t, start: t, amounts: [0; 3], subtract: false },
            conv: conv::Conv::new(1),
            cotacoes: Default::default(),
            moedas: [1, 0],
            graf: Default::default(),
        }
    }

    /// A memória é a mesma na Padrão e na Científica; o histórico é um para cada, como no original.
    fn move_shared(&mut self, from: i32, to: i32) {
        // A Padrão guarda a lista quando a Científica não está aberta.
        if from == 1 {
            self.std.memory = std::mem::take(&mut self.sci.memory);
        }
        if to == 1 {
            self.sci.memory = std::mem::take(&mut self.std.memory);
        }
    }

    /// Textos da lista de memória do modo atual.
    fn memory_items(&self) -> Vec<String> {
        match self.mode {
            0 => self.std.memory.iter().map(|m| m.fmt(engine::DIGITOS)).collect(),
            1 => self.sci.memory.iter().map(|m| m.fmt(sci::DIGITOS)).collect(),
            2 => self.prog.memory.iter().map(|m| prog::format_in(self.prog.width.norm(*m), self.prog.base, self.prog.width)).collect(),
            _ => vec![],
        }
    }

    /// M+ / M- num item da lista.
    fn memory_add(&mut self, i: usize, subtract: bool) {
        if self.has_error() {
            return;
        }
        let sign = |v: num::Num| if subtract { -v } else { v };
        match self.mode {
            0 => {
                let v = sign(self.std.current());
                engine::mem_soma(&mut self.std.memory, i, v);
                self.std.congelar();
            }
            1 => {
                let v = sign(self.sci.current());
                engine::mem_soma(&mut self.sci.memory, i, v);
                self.sci.congelar();
            }
            2 => {
                let v = self.prog.current();
                self.prog.mem_soma(i, if subtract { v.wrapping_neg() } else { v });
                self.prog.congelar();
            }
            _ => {}
        }
    }

    fn memory_clear(&mut self, i: usize) {
        match self.mode {
            0 if i < self.std.memory.len() => drop(self.std.memory.remove(i)),
            1 if i < self.sci.memory.len() => drop(self.sci.memory.remove(i)),
            2 if i < self.prog.memory.len() => drop(self.prog.memory.remove(i)),
            _ => {}
        }
    }

    /// Cotação do par aberto no conversor de moeda.
    fn acertar_moeda(&mut self) {
        if self.conv.moeda() {
            self.moedas = self.conv.units;
            let [a, b] = self.conv.units.map(moeda::codigo);
            self.conv.taxa = self.cotacoes.achar(a, b).map(|c| c.taxa);
        }
    }

    fn open_converter(&mut self, cat: usize) {
        self.conv = conv::Conv::new(cat);
        if self.conv.moeda() {
            self.conv.units = self.moedas;
            self.acertar_moeda();
        }
    }

    /// O modo atual está mostrando um erro (divisão por zero, entrada inválida...)?
    fn has_error(&self) -> bool {
        match self.mode {
            0 => self.std.error.is_some(),
            1 => self.sci.error.is_some(),
            2 => self.prog.error.is_some(),
            _ => false,
        }
    }

    fn history(&self) -> &Vec<History> {
        if self.mode == 1 { &self.sci.history } else { &self.std.history }
    }
}

// ---------- persistência do último modo ----------

fn mode_id(mode: i32) -> String {
    match mode {
        0 => "padrao".into(),
        1 => "cientifica".into(),
        2 => "programador".into(),
        3 => "data".into(),
        4 => "grafico".into(),
        m => format!("conv:{}", conv::CATEGORIES.get((m - CONV_BASE) as usize).map(|c| c.id).unwrap_or("")),
    }
}

fn mode_from_id(id: &str) -> i32 {
    match id {
        "padrao" => 0,
        "cientifica" => 1,
        "programador" => 2,
        "data" => 3,
        "grafico" => 4,
        s => s
            .strip_prefix("conv:")
            .and_then(|c| conv::CATEGORIES.iter().position(|x| x.id == c))
            .map(|i| CONV_BASE + i as i32)
            .unwrap_or(0),
    }
}

fn config_path() -> std::path::PathBuf {
    fluent::data_dir(APP).join("config.txt")
}

fn load_config(s: &mut State) {
    read_config(s, &std::fs::read_to_string(config_path()).unwrap_or_default());
    s.cotacoes = moeda::Cotacoes::ler(&std::fs::read_to_string(rates_path()).unwrap_or_default());
}

fn read_config(s: &mut State, text: &str) {
    for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
        let v = v.trim();
        match k.trim() {
            "modo" => s.mode = mode_from_id(v),
            "angulo" => s.sci.set_angle(match v {
                "RAD" => sci::Angle::Rad,
                "GRAD" => sci::Angle::Grad,
                _ => sci::Angle::Deg,
            }),
            "moedas" => {
                if let Some((a, b)) = v.split_once(' ').and_then(|(a, b)| Some((moeda::indice(a)?, moeda::indice(b)?))) {
                    s.moedas = [a, b];
                }
            }
            "grafico" => {
                let n: Vec<i32> = v.split(' ').filter_map(|x| x.parse().ok()).collect();
                if let [u, e, g, x] = n[..] {
                    s.graf = grafico::Ajustes { unidade: u.clamp(0, 2), espessura: e.clamp(0, 3), grade: g != 0, eixos: x != 0 };
                }
            }
            _ => {}
        }
    }
}

fn config_text(s: &State) -> String {
    let g = s.graf;
    format!(
        "modo={}\nangulo={}\nmoedas={} {}\ngrafico={} {} {} {}\n",
        mode_id(s.mode),
        s.sci.angle.label(),
        moeda::codigo(s.moedas[0]),
        moeda::codigo(s.moedas[1]),
        g.unidade,
        g.espessura,
        g.grade as i32,
        g.eixos as i32
    )
}

fn save_config(s: &State) {
    let _ = moeda::gravar(&config_path(), &config_text(s));
}

fn rates_path() -> std::path::PathBuf {
    fluent::data_dir(APP).join("cotacoes.txt")
}

// ---------- atualização da interface ----------

fn mode_title(mode: i32) -> String {
    match mode {
        0 => "Padrão".into(),
        1 => "Científica".into(),
        2 => "Programador".into(),
        3 => "Cálculo de data".into(),
        4 => "Gráfico".into(),
        m => conv::CATEGORIES.get((m - CONV_BASE) as usize).map(|c| c.name).unwrap_or("").into(),
    }
}

fn history_model(h: &[History]) -> ModelRc<HistoryItem> {
    let items: Vec<HistoryItem> = h
        .iter()
        .map(|h| HistoryItem { expression: h.expression.clone().into(), result: h.result.clone().into() })
        .collect();
    ModelRc::new(VecModel::from(items))
}

fn date_parts(d: NaiveDate) -> DateParts {
    use chrono::Datelike;
    DateParts { day: d.day() as i32, month: date::MONTHS[d.month0() as usize].into(), year: d.year() }
}

fn refresh(ui: &App, s: &State) {
    let nav = ui.global::<Nav>();
    nav.set_mode(s.mode);
    nav.set_title(mode_title(s.mode).into());
    match s.mode {
        0 => {
            let g = ui.global::<Std>();
            g.set_display(s.std.display().into());
            g.set_expression(s.std.expression.clone().into());
            g.set_error(s.std.error.is_some());
            g.set_has_memory(!s.std.memory.is_empty());
        }
        1 => {
            let g = ui.global::<Sci>();
            let c = &s.sci;
            g.set_display(c.display().into());
            g.set_expression(c.expression().into());
            g.set_error(c.error.is_some());
            g.set_has_memory(!c.memory.is_empty());
            g.set_angle(c.angle.label().into());
            g.set_second(c.second);
            g.set_trig_second(c.trig_second);
            g.set_hyp(c.hyp);
            g.set_fe(c.fe);
            g.set_parens(c.open_parens());
        }
        2 => {
            let g = ui.global::<Prog>();
            let p = &s.prog;
            g.set_display(p.display().into());
            g.set_expression(p.expression().into());
            g.set_error(p.error.is_some());
            g.set_has_memory(!p.memory.is_empty());
            g.set_hex(p.in_base(prog::Base::Hex).into());
            g.set_dec(p.in_base(prog::Base::Dec).into());
            g.set_oct(p.in_base(prog::Base::Oct).into());
            g.set_bin(p.in_base(prog::Base::Bin).into());
            g.set_base(p.base.index());
            g.set_width(p.width.label().into());
            g.set_width_bits(p.width.bits() as i32);
            g.set_shift_mode(p.shift as i32);
            g.set_parens(p.open_parens());
            let bits: Vec<bool> = (0..64).map(|i| p.bit(i)).collect();
            g.set_bits(ModelRc::new(VecModel::from(bits)));
        }
        3 => {
            let g = ui.global::<DateCalc>();
            let d = &s.date;
            g.set_mode(d.mode);
            g.set_from(date_parts(d.from));
            g.set_to(date_parts(d.to));
            g.set_start(date_parts(d.start));
            g.set_years(d.amounts[0] as i32);
            g.set_months(d.amounts[1] as i32);
            g.set_days(d.amounts[2] as i32);
            g.set_subtract(d.subtract);
            let diff = date::diff(d.from, d.to);
            g.set_diff_text(date::diff_text(&diff).into());
            let total = if diff.total_days > 0 && diff.years + diff.months + diff.weeks > 0 { date::total_text(&diff) } else { String::new() };
            g.set_total_text(total.into());
            let r = date::add(d.start, d.amounts[0], d.amounts[1], d.amounts[2], d.subtract);
            g.set_result_text(r.map(date::long_date).unwrap_or_else(|| "Fora do intervalo".into()).into());
        }
        4 => {}
        _ => {
            let g = ui.global::<Conv>();
            let c = &s.conv;
            let cat = c.category();
            let names: Vec<SharedString> = cat.units.iter().map(|u| SharedString::from(u.name)).collect();
            if g.get_units().row_count() != names.len() || g.get_units().row_data(0) != names.first().cloned() {
                g.set_units(ModelRc::new(VecModel::from(names)));
            }
            g.set_unit_a(c.units[0] as i32);
            g.set_unit_b(c.units[1] as i32);
            let [a, b] = c.values();
            g.set_value_a(a.into());
            g.set_value_b(b.into());
            g.set_active(c.active as i32);
            g.set_negative(cat.negative);
            let is_money = c.moeda();
            if is_money {
                g.set_formula("".into());
                refresh_money(ui, s);
            } else {
                let one = conv::convert(cat, c.units[0], c.units[1], 1.0);
                g.set_formula(format!("1 {} = {} {}", cat.units[c.units[0]].name, format_number(one), cat.units[c.units[1]].name).into());
            }
            ui.global::<Moeda>().set_ligada(is_money);
            let similar: Vec<SharedString> = c.comparacoes().into_iter().map(Into::into).collect();
            g.set_parecidos(ModelRc::new(VecModel::from(similar)));
        }
    }
    ui.global::<Hist>().set_items(history_model(s.history()));
    let mem: Vec<SharedString> = s.memory_items().into_iter().map(Into::into).collect();
    ui.global::<Mem>().set_items(ModelRc::new(VecModel::from(mem)));
}

/// Situação da cotação do par aberto: de quando é e de onde veio.
fn refresh_money(ui: &App, s: &State) {
    let g = ui.global::<Moeda>();
    let [a, b] = s.conv.units.map(moeda::codigo);
    let text = match s.cotacoes.achar(a, b) {
        _ if a == b => "Escolha duas moedas diferentes.".to_string(),
        None => "Sem cotação para este par. Este app não usa a internet: digite a cotação que você quer usar.".into(),
        Some(c) => {
            let when = c.quando.format("%d/%m/%Y às %H:%M");
            if c.via.len() > 2 {
                format!("Calculada com cotações digitadas por você ({}). A mais antiga é de {when}.", c.via.join(" → "))
            } else {
                format!("1 {a} = {} {b}, cotação digitada por você em {when}.", format_number(c.taxa))
            }
        }
    };
    g.set_data(text.into());
    g.set_tem_cotacao(s.conv.taxa.is_some());
    g.set_direta(s.cotacoes.tem(a, b));
    let label = format!("1 {a} em {b}?");
    if g.get_rotulo() != label.as_str() {
        g.set_rotulo(label.into());
        g.set_digitada("".into());
        g.set_erro("".into());
    }
}

use slint::Model;

// ---------- teclado ----------

fn is(text: &str, k: Key) -> bool {
    let c: char = k.into();
    text.chars().eq(std::iter::once(c))
}

/// Teclas comuns a Padrão e Científica.
fn calc_key(text: &str, ctrl: bool) -> Option<&'static str> {
    if ctrl {
        return match text.to_ascii_lowercase().as_str() {
            "m" => Some("MS"),
            "r" => Some("MR"),
            "p" => Some("M+"),
            "q" => Some("M-"),
            "l" => Some("MC"),
            _ => None,
        };
    }
    if is(text, Key::Return) {
        return Some("=");
    }
    if is(text, Key::Backspace) {
        return Some("back");
    }
    if is(text, Key::Escape) {
        return Some("C");
    }
    if is(text, Key::Delete) {
        return Some("CE");
    }
    if is(text, Key::F9) {
        return Some("neg");
    }
    Some(match text {
        "0" => "0",
        "1" => "1",
        "2" => "2",
        "3" => "3",
        "4" => "4",
        "5" => "5",
        "6" => "6",
        "7" => "7",
        "8" => "8",
        "9" => "9",
        "," | "." => ",",
        "+" => "+",
        "-" => "-",
        "*" => "*",
        "/" => "/",
        "=" => "=",
        "@" => "sqrt",
        "q" | "Q" => "sqr",
        "r" | "R" => "inv",
        _ => return None,
    })
}

fn sci_key(text: &str, ctrl: bool, shift: bool) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let upper = shift || (text != lower);
    if is(text, Key::F3) {
        return Some("rad_deg");
    }
    if is(text, Key::F4) {
        return Some("rad_rad");
    }
    if is(text, Key::F5) {
        return Some("rad_grad");
    }
    // Trigonometria: s/c/t; Shift = inversa; Ctrl = hiperbólica (Ctrl+O = cosh, como no Windows).
    let trig = match lower.as_str() {
        "s" => Some("sin"),
        "c" if !ctrl => Some("cos"),
        "o" => Some("cos"),
        "u" => Some("sec"),
        "i" => Some("csc"),
        "j" => Some("cot"),
        "c" if ctrl && upper => Some("cos"),
        "t" => Some("tan"),
        _ => None,
    };
    if let Some(t) = trig {
        const NAMES: [[&str; 4]; 6] = [
            // normal, Shift, Ctrl, Ctrl+Shift
            ["sin", "asin", "sinh", "asinh"],
            ["cos", "acos", "cosh", "acosh"],
            ["tan", "atan", "tanh", "atanh"],
            ["sec", "asec", "sech", "asech"],
            ["csc", "acsc", "csch", "acsch"],
            ["cot", "acot", "coth", "acoth"],
        ];
        return NAMES.iter().find(|n| n[0] == t).map(|n| n[upper as usize + 2 * ctrl as usize]);
    }
    if ctrl {
        return match lower.as_str() {
            "g" => Some("exp10"),
            "n" => Some("expe"),
            "y" => Some("root"),
            "b" => Some("cbrt"),
            _ => calc_key(text, true),
        };
    }
    Some(match text {
        "(" => "(",
        ")" => ")",
        "!" => "fact",
        "#" => "cube",
        "^" | "y" | "Y" => "pow",
        "l" => "log",
        "L" => "logy",
        "n" | "N" => "ln",
        "p" | "P" => "pi",
        "e" => "e",
        "x" | "X" => "exp",
        "d" | "D" => "mod",
        "v" | "V" => "fe",
        "m" | "M" => "dms",
        "%" => "mod",
        "|" => "abs",
        "[" => "floor",
        "]" => "ceil",
        "g" | "G" => "exp2",
        _ => return calc_key(text, false),
    })
}

fn prog_key(text: &str, ctrl: bool) -> Option<String> {
    if ctrl {
        return calc_key(text, true).map(Into::into);
    }
    let named = [
        (Key::Return, "="),
        (Key::Backspace, "back"),
        (Key::Escape, "clear"),
        (Key::Delete, "CE"),
        (Key::F9, "neg"),
        (Key::F5, "base:0"),
        (Key::F6, "base:1"),
        (Key::F7, "base:2"),
        (Key::F8, "base:3"),
        (Key::F12, "width:Q"),
        (Key::F2, "width:D"),
        (Key::F3, "width:W"),
        (Key::F4, "width:B"),
    ];
    for (k, name) in named {
        if is(text, k) {
            return Some(name.into());
        }
    }
    let mut chars = text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else { return None };
    if c.is_ascii_hexdigit() {
        return Some(c.to_ascii_uppercase().to_string());
    }
    Some(
        match c {
            '+' => "+",
            '-' => "-",
            '*' => "*",
            '/' => "/",
            '%' => "%",
            '&' => "and",
            '|' => "or",
            '^' => "xor",
            '~' => "not",
            '<' => "lsh",
            '>' => "rsh",
            '(' => "(",
            ')' => ")",
            '=' => "=",
            // Girar os bits, como no original.
            'j' | 'J' => "rol",
            'k' | 'K' => "ror",
            _ => return None,
        }
        .into(),
    )
}

fn conv_key(text: &str) -> Option<&'static str> {
    if is(text, Key::Backspace) {
        return Some("back");
    }
    if is(text, Key::Escape) || is(text, Key::Delete) {
        return Some("CE");
    }
    if is(text, Key::F9) {
        return Some("neg");
    }
    Some(match text {
        "0" => "0",
        "1" => "1",
        "2" => "2",
        "3" => "3",
        "4" => "4",
        "5" => "5",
        "6" => "6",
        "7" => "7",
        "8" => "8",
        "9" => "9",
        "," | "." => ",",
        "-" => "neg",
        _ => return None,
    })
}

fn press_sci(s: &mut State, k: &str) {
    match k {
        "rad_deg" => s.sci.set_angle(sci::Angle::Deg),
        "rad_rad" => s.sci.set_angle(sci::Angle::Rad),
        "rad_grad" => s.sci.set_angle(sci::Angle::Grad),
        _ => s.sci.press(k),
    }
    if matches!(k, "rad_deg" | "rad_rad" | "rad_grad" | "angle") {
        save_config(s);
    }
}

fn press_prog(s: &mut State, k: &str) {
    if let Some(b) = k.strip_prefix("base:") {
        s.prog.set_base(prog::Base::from_index(b.parse().unwrap_or(1)));
    } else if let Some(w) = k.strip_prefix("width:") {
        s.prog.set_width(match w {
            "D" => prog::Width::Dword,
            "W" => prog::Width::Word,
            "B" => prog::Width::Byte,
            _ => prog::Width::Qword,
        });
    } else {
        s.prog.press(k);
    }
}

/// Texto que vai para a área de transferência (sem separador de milhar).
fn copy_text(s: &State) -> String {
    match s.mode {
        0 => s.std.display().replace('.', ""),
        1 => s.sci.display().replace('.', ""),
        2 => s.prog.display().replace([' ', '.'], ""),
        3 => {
            let d = &s.date;
            if d.mode == 0 { date::diff_text(&date::diff(d.from, d.to)) } else { date::add(d.start, d.amounts[0], d.amounts[1], d.amounts[2], d.subtract).map(date::long_date).unwrap_or_default() }
        }
        _ => s.conv.values()[1 - s.conv.active].replace('.', ""),
    }
}

/// Teclas de um texto colado: números e, nos três primeiros modos, a expressão inteira
/// ("1.234,5 × (2 + 3)"). `None` se houver algo que a calculadora não entende.
fn paste_keys(mode: i32, base: prog::Base, text: &str) -> Option<Vec<String>> {
    let t: Vec<char> = text.trim().chars().filter(|c| !c.is_whitespace() && *c != '_' && *c != '\'').collect();
    if t.is_empty() || t.len() > 2000 {
        return None;
    }
    // "1.234,5" (pt-BR) ou "1,234.5": o último separador é o decimal. Um ponto só, seguido
    // de exatamente 3 algarismos, fica como decimal, igual ao original.
    let last = t.iter().rposition(|c| *c == ',' || *c == '.');
    let both = t.contains(&',') && t.contains(&'.');
    let decimal = match last {
        Some(i) if both => t[i],
        Some(i) if t.iter().filter(|c| **c == t[i]).count() > 1 && !t.iter().any(|c| "+-*/×÷−(".contains(*c)) => ' ',
        Some(i) => t[i],
        None => ' ',
    };
    let mut keys: Vec<String> = vec![];
    let mut start = true; // começo de um operando: aqui "-" é sinal
    let mut minus = false;
    let mut i = 0;
    while i < t.len() {
        let c = t[i];
        let digit = if mode == 2 { c.is_digit(base.radix()) } else { c.is_ascii_digit() };
        if digit || (c == decimal && mode != 2) {
            // Um número inteiro (com expoente na Científica).
            while i < t.len() {
                let c = t[i];
                if mode == 2 && c.is_digit(base.radix()) || c.is_ascii_digit() {
                    if mode == 2 && !c.is_digit(base.radix()) {
                        return None;
                    }
                    keys.push(c.to_ascii_uppercase().to_string());
                } else if c == decimal && mode != 2 {
                    keys.push(",".into());
                } else if c == '.' || c == ',' {
                    // separador de milhar
                } else if mode == 1 && (c == 'e' || c == 'E') && t.get(i + 1).is_some_and(|n| n.is_ascii_digit() || *n == '+' || *n == '-') {
                    keys.push("exp".into());
                    if matches!(t[i + 1], '+' | '-') {
                        if t[i + 1] == '-' {
                            keys.push("neg".into());
                        }
                        i += 1;
                    }
                } else {
                    break;
                }
                i += 1;
            }
            if std::mem::take(&mut minus) {
                // Com expoente, "neg" trocaria o sinal dele: aplica por função no fim do número.
                match keys.iter().rposition(|k| k == "exp") {
                    Some(p) if keys[p..].iter().all(|k| k.len() == 1 || k == "exp" || k == "neg") => keys.insert(p, "neg".into()),
                    _ => keys.push("neg".into()),
                }
            }
            start = false;
            continue;
        }
        let k = match c {
            '-' | '−' | '–' if start => {
                minus = !minus;
                i += 1;
                continue;
            }
            '+' if start => {
                i += 1;
                continue;
            }
            '+' => "+",
            '-' | '−' | '–' => "-",
            '*' | '×' | '·' => "*",
            '/' | '÷' | ':' => "/",
            '^' if mode == 1 => "pow",
            '%' if mode == 0 || mode == 2 => "%",
            '(' if mode == 1 || mode == 2 => "(",
            ')' if mode == 1 || mode == 2 => ")",
            'π' if mode == 1 => "pi",
            '&' if mode == 2 => "and",
            '|' if mode == 2 => "or",
            '=' if i + 1 == t.len() => "=",
            _ => return None,
        };
        if minus {
            return None; // "-(" não tem tecla que faça isso
        }
        if mode > 2 {
            return None; // conversor e datas: só números
        }
        start = !matches!(k, ")" | "%" | "pi");
        keys.push(k.into());
        i += 1;
    }
    (!minus && !keys.is_empty()).then_some(keys)
}

/// Cola um número ou uma expressão. Devolve `false` quando não dá para entender o texto.
fn paste(s: &mut State, text: &str) -> bool {
    let Some(keys) = paste_keys(s.mode, s.prog.base, text) else { return false };
    let single = keys.iter().all(|k| k.len() == 1 && !"+-*/%()=".contains(k.as_str()) || k == "neg" || k == "exp");
    match s.mode {
        0 => {
            // Um número só entra como operando da conta em andamento.
            s.std.press(if single && s.std.error.is_none() { "CE" } else { "C" });
            keys.iter().for_each(|k| s.std.press(k));
        }
        1 => {
            s.sci.press(if single && s.sci.error.is_none() { "CE" } else { "C" });
            keys.iter().for_each(|k| s.sci.press(k));
        }
        2 => {
            s.prog.press(if single && s.prog.error.is_none() { "CE" } else { "clear" });
            keys.iter().for_each(|k| s.prog.press(k));
        }
        3 | 4 => return false,
        _ => {
            s.conv.press("CE");
            keys.iter().for_each(|k| s.conv.press(k));
        }
    }
    true
}

/// Pinta o fundo de vermelho quando uma operação acaba de dar erro (divisão por zero etc.).
fn error_event(had_error: bool, s: &State) {
    if !had_error && s.has_error() {
        fluent::tema::evento(fluent::tema::Evento::Erro);
    }
}

fn select_mode(s: &mut State, mode: i32) {
    if mode == s.mode {
        return;
    }
    let valid = (0..=4).contains(&mode) || (CONV_BASE..CONV_BASE + conv::CATEGORIES.len() as i32).contains(&mode);
    if !valid {
        return;
    }
    s.move_shared(s.mode, mode);
    if mode >= CONV_BASE {
        let cat = (mode - CONV_BASE) as usize;
        if s.conv.cat != cat {
            s.open_converter(cat);
        }
    }
    s.mode = mode;
    save_config(s);
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = App::new()?;
    fluent::maktub!(ui);

    let mut state = State::new();
    load_config(&mut state);
    if state.mode >= CONV_BASE {
        state.open_converter((state.mode - CONV_BASE) as usize);
    }
    let state = Rc::new(RefCell::new(state));

    let entries: Vec<NavEntry> =
        conv::CATEGORIES.iter().map(|c| NavEntry { label: c.name.into(), glyph: c.glyph.into() }).collect();
    ui.global::<Nav>().set_converters(ModelRc::new(VecModel::from(entries)));
    refresh(&ui, &state.borrow());

    let st = state.clone();
    let graph = grafico::ligar(&ui, state.borrow().graf, move |a| {
        let mut s = st.borrow_mut();
        s.graf = a;
        save_config(&s);
    });

    // Liga um callback que muda o estado e redesenha.
    macro_rules! on {
        ($global:ident, $cb:ident, |$s:ident $(, $arg:ident : $ty:ty)*| $body:expr) => {{
            let weak = ui.as_weak();
            let st = state.clone();
            ui.global::<$global>().$cb(move |$($arg: $ty),*| {
                let Some(ui) = weak.upgrade() else { return };
                let had_error = st.borrow().has_error();
                {
                    let $s = &mut *st.borrow_mut();
                    $body;
                }
                error_event(had_error, &st.borrow());
                refresh(&ui, &st.borrow());
            });
        }};
    }

    let weak = ui.as_weak();
    let st = state.clone();
    ui.global::<Nav>().on_select(move |m| {
        let Some(ui) = weak.upgrade() else { return };
        select_mode(&mut st.borrow_mut(), m);
        ui.global::<Nav>().set_open(false);
        ui.set_show_history(false);
        refresh(&ui, &st.borrow());
    });
    on!(Hist, on_recall, |s, i: i32| {
        if s.mode == 1 {
            if let Some(h) = s.sci.history.get(i as usize).cloned() {
                s.sci.recall(&h);
            }
        } else {
            s.std.recall(i as usize);
        }
    });
    on!(Hist, on_clear, |s| {
        if s.mode == 1 { s.sci.history.clear() } else { s.std.history.clear() }
    });
    on!(Hist, on_remove, |s, i: i32| {
        let h = if s.mode == 1 { &mut s.sci.history } else { &mut s.std.history };
        if (i as usize) < h.len() {
            h.remove(i as usize);
        }
    });
    on!(Mem, on_recall, |s, i: i32| match s.mode {
        0 => s.std.recall_memory(i as usize),
        1 => s.sci.recall_memory(i as usize),
        2 => s.prog.recall_memory(i as usize),
        _ => {}
    });
    on!(Mem, on_clear, |s, i: i32| s.memory_clear(i as usize));
    on!(Mem, on_add, |s, i: i32| s.memory_add(i as usize, false));
    on!(Mem, on_sub, |s, i: i32| s.memory_add(i as usize, true));
    on!(Mem, on_clear_all, |s| match s.mode {
        0 => s.std.memory.clear(),
        1 => s.sci.memory.clear(),
        _ => s.prog.memory.clear(),
    });
    on!(Std, on_key, |s, k: SharedString| s.std.press(k.as_str()));
    on!(Sci, on_key, |s, k: SharedString| press_sci(s, k.as_str()));
    on!(Prog, on_key, |s, k: SharedString| s.prog.press(k.as_str()));
    on!(Prog, on_set_base, |s, b: i32| s.prog.set_base(prog::Base::from_index(b)));
    on!(Prog, on_cycle_width, |s| {
        let w = s.prog.width.next();
        s.prog.set_width(w);
    });
    on!(Prog, on_set_shift, |s, m: i32| {
        s.prog.shift = match m {
            1 => prog::ShiftMode::Logical,
            2 => prog::ShiftMode::Rotate,
            _ => prog::ShiftMode::Arithmetic,
        }
    });
    on!(Prog, on_toggle_bit, |s, i: i32| s.prog.toggle_bit(i as u32));
    on!(DateCalc, on_set_mode, |s, m: i32| s.date.mode = m);
    on!(DateCalc, on_set_subtract, |s, b: bool| s.date.subtract = b);
    on!(DateCalc, on_step, |s, which: i32, part: i32, delta: i32| {
        let d = &mut s.date;
        let target = match which {
            0 => &mut d.from,
            1 => &mut d.to,
            _ => &mut d.start,
        };
        *target = date::step(*target, part, delta);
    });
    on!(DateCalc, on_today, |s, which: i32| {
        let d = &mut s.date;
        match which {
            0 => d.from = today(),
            1 => d.to = today(),
            _ => d.start = today(),
        }
    });
    on!(DateCalc, on_step_amount, |s, which: i32, delta: i32| {
        if let Some(a) = s.date.amounts.get_mut(which as usize) {
            *a = (*a as i32 + delta).clamp(0, 999) as u32;
        }
    });
    on!(Conv, on_key, |s, k: SharedString| s.conv.press(k.as_str()));
    on!(Conv, on_set_unit, |s, field: i32, unit: i32| {
        s.conv.set_unit(field as usize, unit as usize);
        if s.conv.moeda() {
            s.acertar_moeda();
            save_config(s);
        }
    });
    on!(Conv, on_activate, |s, i: i32| s.conv.activate(i as usize));
    on!(Conv, on_swap, |s| {
        s.conv.swap();
        if s.conv.moeda() {
            s.acertar_moeda();
            save_config(s);
        }
    });

    // Moeda: guardar e apagar a cotação digitada.
    let change_rate = |f: Box<dyn Fn(&mut State) -> Result<(), String>>| {
        let (weak, st) = (ui.as_weak(), state.clone());
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let r = {
                let s = &mut *st.borrow_mut();
                let before = s.cotacoes.texto();
                let r = f(s).and_then(|_| {
                    moeda::gravar(&rates_path(), &s.cotacoes.texto()).map_err(|e| {
                        s.cotacoes = moeda::Cotacoes::ler(&before);
                        format!("Não consegui gravar a cotação: {e}")
                    })
                });
                s.acertar_moeda();
                r
            };
            let g = ui.global::<Moeda>();
            match r {
                Ok(()) => {
                    g.set_erro("".into());
                    g.set_digitada("".into());
                    fluent::tema::evento(fluent::tema::Evento::Ok);
                }
                Err(e) => g.set_erro(e.into()),
            }
            refresh(&ui, &st.borrow());
        }
    };
    let typed = Rc::new(RefCell::new(String::new()));
    let t = typed.clone();
    let save_rate = change_rate(Box::new(move |s| {
        let v = moeda::ler_valor(&t.borrow()).ok_or("Digite um número maior que zero, como 5,43.")?;
        let [a, b] = s.conv.units.map(moeda::codigo);
        s.cotacoes.guardar(a, b, v, chrono::Local::now().naive_local()).map_err(Into::into)
    }));
    ui.global::<Moeda>().on_guardar(move |v| {
        *typed.borrow_mut() = v.to_string();
        save_rate();
    });
    ui.global::<Moeda>().on_apagar(change_rate(Box::new(|s| {
        let [a, b] = s.conv.units.map(moeda::codigo);
        s.cotacoes.apagar(a, b);
        Ok(())
    })));

    // Sempre visível: janela pequena por cima das outras; ao voltar, o tamanho de antes.
    let normal_size = Rc::new(std::cell::Cell::new(None));
    let weak = ui.as_weak();
    ui.on_mudar_mini(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        if on == ui.get_mini() {
            return;
        }
        let w = ui.window();
        if on {
            normal_size.set(Some(w.size()));
            ui.set_show_history(false);
            ui.set_mini(true);
            w.set_size(slint::LogicalSize::new(300.0, 390.0));
        } else {
            ui.set_mini(false);
            if let Some(s) = normal_size.take() {
                w.set_size(s);
            }
        }
    });

    let weak = ui.as_weak();
    let st = state.clone();
    ui.on_key_event(move |text, ctrl, shift, alt| {
        let Some(ui) = weak.upgrade() else { return false };
        let text = text.as_str();
        if !alt && st.borrow().mode == 4 {
            return grafico::tecla(&ui, &graph, text, ctrl);
        }
        let had_error = st.borrow().has_error();
        let handled = {
            let s = &mut *st.borrow_mut();
            if alt {
                // Alt+1..6: Padrão, Científica, Gráfico, Programador, Cálculo de data, Moeda.
                let mode = match text {
                    "1" => Some(0),
                    "2" => Some(1),
                    "3" => Some(4),
                    "4" => Some(2),
                    "5" => Some(3),
                    "6" => Some(CONV_BASE),
                    _ => None,
                };
                if let Some(m) = mode {
                    if ui.get_mini() {
                        ui.invoke_mudar_mini(false);
                    }
                    select_mode(s, m);
                    ui.global::<Nav>().set_open(false);
                    ui.global::<Mem>().set_open(false);
                    ui.set_show_history(false);
                    true
                } else if is(text, Key::UpArrow) && s.mode == 0 && !ui.get_tema() {
                    ui.invoke_mudar_mini(true);
                    return true;
                } else if is(text, Key::DownArrow) && ui.get_mini() {
                    ui.invoke_mudar_mini(false);
                    return true;
                } else {
                    false
                }
            } else if ctrl && shift && text.eq_ignore_ascii_case("d") {
                if s.mode == 1 { s.sci.history.clear() } else { s.std.history.clear() }
                true
            } else if ctrl && text.eq_ignore_ascii_case("c") && !(s.mode == 1 && shift) {
                let copied = area::copiar(copy_text(s));
                fluent::tema::evento(if copied { fluent::tema::Evento::Ok } else { fluent::tema::Evento::Erro });
                true
            } else if ctrl && text.eq_ignore_ascii_case("v") {
                if let Some(t) = area::ler() {
                    if !paste(s, &t) {
                        fluent::tema::evento(fluent::tema::Evento::Erro);
                    }
                }
                true
            } else if ctrl && text.eq_ignore_ascii_case("h") && (s.mode == 0 || s.mode == 1) && !ui.get_mini() {
                ui.set_show_history(!ui.get_show_history());
                true
            } else {
                match s.mode {
                    0 => calc_key(text, ctrl).map(|k| s.std.press(k)).is_some(),
                    1 => sci_key(text, ctrl, shift).map(|k| press_sci(s, k)).is_some(),
                    2 => prog_key(text, ctrl).map(|k| press_prog(s, &k)).is_some(),
                    3 => false,
                    _ => (!ctrl).then(|| conv_key(text)).flatten().map(|k| s.conv.press(k)).is_some(),
                }
            }
        };
        if handled {
            error_event(had_error, &st.borrow());
            refresh(&ui, &st.borrow());
        }
        handled
    });

    fluent::run(&ui, fluent::Backdrop::Mica)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pasted(mode: i32, text: &str) -> Option<String> {
        let mut s = State::new();
        s.mode = mode;
        paste(&mut s, text).then(|| match mode {
            0 => s.std.display(),
            1 => s.sci.display(),
            2 => s.prog.display(),
            _ => s.conv.values()[s.conv.active].clone(),
        })
    }

    #[test]
    fn colar_numeros_e_expressoes() {
        assert_eq!(pasted(0, " 1.234,56 ").unwrap(), "1.234,56");
        assert_eq!(pasted(0, "1,234.56").unwrap(), "1.234,56");
        assert_eq!(pasted(0, "1.234.567").unwrap(), "1.234.567");
        assert_eq!(pasted(0, "3.5").unwrap(), "3,5");
        assert_eq!(pasted(0, "-7").unwrap(), "-7");
        assert_eq!(pasted(0, "2+3*4=").unwrap(), "20");
        assert_eq!(pasted(1, "2+3*4=").unwrap(), "14");
        assert_eq!(pasted(1, "(1,5 + 2,5) × -2 =").unwrap(), "-8");
        assert_eq!(pasted(1, "1,5e-3").unwrap(), "1,5e-3");
        assert_eq!(pasted(1, "-1,5e+3=").unwrap(), "-1.500");
        assert_eq!(pasted(2, "10 + 5 =").unwrap(), "15");
        assert_eq!(pasted(CONV_BASE + 1, "12,5").unwrap(), "12,5");
        assert_eq!(pasted(0, "olá"), None);
        assert_eq!(pasted(0, "2*(3+4)"), None);
        assert_eq!(pasted(2, "FF"), None); // em decimal, FF não é número
        assert_eq!(pasted(CONV_BASE + 1, "1+1"), None);
    }

    #[test]
    fn ajustes_antigos_continuam_valendo() {
        let mut s = State::new();
        read_config(&mut s, "modo=programador\nangulo=RAD\n");
        assert_eq!((s.mode, s.sci.angle), (2, sci::Angle::Rad));
        let mut s = State::new();
        read_config(&mut s, "modo=conv:massa\nangulo=DEG\n");
        assert_eq!(mode_title(s.mode), "Peso e massa");
        s.moedas = [2, 0];
        s.graf.espessura = 3;
        let t = config_text(&s);
        let mut n = State::new();
        read_config(&mut n, &t);
        assert_eq!((n.mode, n.moedas, n.graf.espessura), (s.mode, [2, 0], 3));
        read_config(&mut n, "modo=xyz\nmoedas=AAA BBB\ngrafico=9 9\nlixo");
        assert_eq!((n.mode, n.moedas), (0, [2, 0]));
    }

    #[test]
    fn memoria_compartilhada_e_historico_separado() {
        let mut s = State::new();
        for k in ["5", "MS", "+", "1", "="] {
            s.std.press(k);
        }
        s.move_shared(0, 1);
        s.mode = 1;
        assert_eq!(s.memory_items(), ["5"]);
        assert!(s.history().is_empty());
        s.sci.press("2");
        s.memory_add(0, true);
        assert_eq!(s.memory_items(), ["3"]);
        s.move_shared(1, 0);
        s.mode = 0;
        assert_eq!((s.memory_items(), s.history().len()), (vec!["3".to_string()], 1));
        s.memory_clear(0);
        assert!(s.memory_items().is_empty());
    }

    #[test]
    fn atalhos_da_cientifica() {
        assert_eq!(sci_key("s", true, false), Some("sinh"));
        assert_eq!(sci_key("S", false, true), Some("asin"));
        assert_eq!(sci_key("o", true, false), Some("cosh"));
        assert_eq!(sci_key("u", false, false), Some("sec"));
        assert_eq!(sci_key("J", true, true), Some("acoth"));
        assert_eq!(sci_key("L", false, true), Some("logy"));
        assert_eq!(sci_key("m", true, false), Some("MS"));
        assert_eq!(prog_key("m", true).as_deref(), Some("MS"));
        assert_eq!(prog_key("j", false).as_deref(), Some("rol"));
    }
}
