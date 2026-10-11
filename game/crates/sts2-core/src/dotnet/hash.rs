//! `StringHelper.GetDeterministicHashCode`, `SnakeCase`, `Slugify`, `SeedHelper.CanonicalizeSeed`.

/// Two-accumulator x33 hash over UTF-16 code units, wrapping i32 arithmetic.
pub fn deterministic_hash_code(s: &str) -> i32 {
    let u: Vec<u16> = s.encode_utf16().collect();
    let mut num: i32 = 352654597;
    let mut num2: i32 = num;
    let mut i = 0;
    while i < u.len() {
        num = (num.wrapping_shl(5).wrapping_add(num)) ^ (u[i] as i32);
        if i == u.len() - 1 {
            break;
        }
        num2 = (num2.wrapping_shl(5).wrapping_add(num2)) ^ (u[i + 1] as i32);
        i += 2;
    }
    num.wrapping_add(num2.wrapping_mul(1566083941))
}

/// `Regex("([A-Za-z0-9]|\G(?!^))([A-Z])").Replace(txt.Trim(), "$1_$2")`.
///
/// Matches are non-overlapping and scanned left to right. A match is an uppercase letter
/// preceded either by an alphanumeric (consumed as group 1) or by the end of the previous
/// match (`\G`, not at string start; group 1 empty).
fn camel_split(txt: &str) -> String {
    let c: Vec<char> = txt.trim().chars().collect();
    let mut out = String::with_capacity(c.len() + 8);
    let mut i = 0;
    // Position where the previous match ended; `\G` matches there (and at 0 initially).
    let mut prev_end = 0usize;
    while i < c.len() {
        // Alternative 1: [A-Za-z0-9] then [A-Z]
        if c[i].is_ascii_alphanumeric() && i + 1 < c.len() && c[i + 1].is_ascii_uppercase() {
            out.push(c[i]);
            out.push('_');
            out.push(c[i + 1]);
            i += 2;
            prev_end = i;
            continue;
        }
        // Alternative 2: \G(?!^) then [A-Z]
        if i == prev_end && i != 0 && c[i].is_ascii_uppercase() {
            out.push('_');
            out.push(c[i]);
            i += 1;
            prev_end = i;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn snake_case(txt: &str) -> String {
    camel_split(txt).to_lowercase()
}

pub fn slugify(txt: &str) -> String {
    let upper = camel_split(txt).to_uppercase();
    // \s+ -> "_"
    let mut s = String::with_capacity(upper.len());
    let mut in_ws = false;
    for ch in upper.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                s.push('_');
            }
            in_ws = true;
        } else {
            in_ws = false;
            s.push(ch);
        }
    }
    s.chars().filter(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || *ch == '_').collect()
}

pub fn canonicalize_seed(seed: &str) -> String {
    seed.to_uppercase().replace('O', "0").replace('I', "1").trim().to_string()
}

/// `RunRngSet.Seed`
pub fn seed_from_string(seed: &str) -> u32 {
    deterministic_hash_code(seed) as u32
}
