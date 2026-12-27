use crate::tts::engine::paradee::locale::Locale;
use std::collections::HashMap;

pub fn read_digits(
    digits: &str,
    locale: Locale,
    table: &HashMap<String, String>,
    before: &str,
) -> String {
    match digits.parse::<u64>() {
        Ok(number) if digits.len() < 10 => read(number, locale, table, before),
        _ => {
            let spoken: Vec<String> = digits
                .bytes()
                .map(|digit| read(u64::from(digit - b'0'), locale, table, "#"))
                .collect();
            spoken.join(" ")
        }
    }
}

fn read(number: u64, locale: Locale, table: &HashMap<String, String>, before: &str) -> String {
    let mut parts = Vec::new();
    match locale {
        Locale::HiIn => hindi(number, table, &mut parts),
        Locale::FrFr => {
            french(number, table, &mut parts);
            let last = parts.len().saturating_sub(1);
            for part in &mut parts[..last] {
                part.retain(|c| c != 'ˈ' && c != 'ˌ');
            }
        }
        Locale::EsEs => {
            spanish(number, table, &mut parts);
            let mut previous = before.chars().last();
            for part in &mut parts {
                if previous.is_some_and(|c| !"#nmɲŋ".contains(c))
                    && let Some((index, hard)) =
                        part.char_indices().find(|&(_, c)| c != 'ˈ' && c != 'ˌ')
                    && let Some(soft) = match hard {
                        'b' => Some("β"),
                        'd' if previous != Some('l') => Some("ð"),
                        'ɡ' => Some("ɣ"),
                        _ => None,
                    }
                {
                    part.replace_range(index..index + hard.len_utf8(), soft);
                }
                previous = part.chars().last();
            }
        }
        Locale::EnUs | Locale::EnGb => {}
    }
    parts.join(" ")
}

fn piece(table: &HashMap<String, String>, name: &str) -> String {
    table.get(name).cloned().unwrap_or_default()
}

fn remainder(
    number: u64,
    locale: Locale,
    table: &HashMap<String, String>,
    parts: &mut Vec<String>,
    start: usize,
) {
    let units = number % 100;
    if number >= 100 {
        let name = match (locale, number) {
            (Locale::EsEs, 101..=199) => "100+".to_owned(),
            _ => (number - units).to_string(),
        };
        parts.push(piece(table, &name));
    }
    parts.extend((units > 0 || parts.len() == start).then(|| piece(table, &units.to_string())));
}

fn hindi(mut number: u64, table: &HashMap<String, String>, parts: &mut Vec<String>) {
    let start = parts.len();
    for (divisor, name) in [(10_000_000, "crore"), (100_000, "lakh"), (1000, "thousand")] {
        if number >= divisor {
            hindi(number / divisor, table, parts);
            parts.push(piece(table, name));
            number %= divisor;
        }
    }
    remainder(number, Locale::HiIn, table, parts, start);
}

fn french(mut number: u64, table: &HashMap<String, String>, parts: &mut Vec<String>) {
    let start = parts.len();
    for (divisor, one, many) in [
        (1_000_000_000, "milliard", "milliards"),
        (1_000_000, "million", "millions"),
        (1000, "thousand", "thousand"),
    ] {
        match number / divisor {
            0 => continue,
            1 => {
                parts.extend((divisor != 1000).then(|| "œ̃".to_owned()));
                parts.push(piece(table, one));
            }
            quotient => {
                french(quotient, table, parts);
                parts.push(piece(table, many));
            }
        }
        number %= divisor;
    }
    remainder(number, Locale::FrFr, table, parts, start);
}

fn spanish(mut number: u64, table: &HashMap<String, String>, parts: &mut Vec<String>) {
    let start = parts.len();
    match number / 1_000_000 {
        0 => {}
        1 => parts.push(piece(table, "millón")),
        millions => {
            spanish(millions, table, parts);
            parts.push(piece(table, "millones"));
        }
    }
    number %= 1_000_000;
    let thousands = number / 1000;
    if thousands > 1 {
        spanish(thousands, table, parts);
        let apocope = thousands % 10 == 1 && thousands % 100 != 11;
        if let Some(last) = parts.last_mut().filter(|last| apocope && last.ends_with('o')) {
            last.pop();
        }
    }
    parts.extend((thousands > 0).then(|| piece(table, "thousand")));
    remainder(number % 1000, Locale::EsEs, table, parts, start);
}
