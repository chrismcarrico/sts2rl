//! Checks the .NET shims against goldens produced by `game/oracle` (real .NET, verbatim game RNG sources).
use serde_json::Value;
use sts2_core::dotnet::hash::{deterministic_hash_code, slugify, snake_case};
use sts2_core::dotnet::slotset::SlotSet;
use sts2_core::dotnet::{introsort, linq, round, Dec, Rng};

fn load(name: &str) -> Value {
    let p = format!("{}/tests/golden/{}", env!("CARGO_MANIFEST_DIR"), name);
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}
fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn f32b(v: &Value) -> f32 {
    f32::from_bits(v.as_str().unwrap().parse::<u32>().unwrap())
}
fn f64b(v: &Value) -> f64 {
    f64::from_bits(v.as_str().unwrap().parse::<u64>().unwrap())
}

#[test]
fn rng_per_seed() {
    let g = load("rng.json");
    for o in g["per_seed"].as_array().unwrap() {
        let seed = o["seed"].as_u64().unwrap() as u32;
        let mut r = Rng::new(seed);
        assert_eq!(ints(&o["next_int_max"]), (0..24).map(|_| r.next_int(i32::MAX) as i64).collect::<Vec<_>>());
        let mut r = Rng::new(seed);
        assert_eq!(ints(&o["next_int_7"]), (0..24).map(|_| r.next_int(7) as i64).collect::<Vec<_>>());
        let mut r = Rng::new(seed);
        assert_eq!(ints(&o["next_int_range_m5_100"]), (0..24).map(|_| r.next_int_range(-5, 100) as i64).collect::<Vec<_>>());
        let mut r = Rng::new(seed);
        assert_eq!(ints(&o["next_int_range_wide"]), (0..8).map(|_| r.next_int_range(i32::MIN, i32::MAX) as i64).collect::<Vec<_>>());
        let mut r = Rng::new(seed);
        let b: Vec<bool> = o["next_bool"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect();
        assert_eq!(b, (0..32).map(|_| r.next_bool()).collect::<Vec<_>>());
        let mut r = Rng::new(seed);
        for v in o["next_float_1"].as_array().unwrap() {
            assert_eq!(f32b(v).to_bits(), r.next_float(1.0).to_bits());
        }
        let mut r = Rng::new(seed);
        for v in o["next_float_095_105"].as_array().unwrap() {
            assert_eq!(f32b(v).to_bits(), r.next_float_range(0.95, 1.05).to_bits());
        }
        let mut r = Rng::new(seed);
        for v in o["next_double"].as_array().unwrap() {
            assert_eq!(f64b(v).to_bits(), r.next_double().to_bits());
        }
        let mut r = Rng::new(seed);
        assert_eq!(ints(&o["next_uint"]), (0..12).map(|_| r.next_unsigned_int_range(3, 4000000000) as i64).collect::<Vec<_>>());
        for (key, (m, s, lo, hi)) in [("gauss_7_1_6_7", (7, 1, 6, 7)), ("gauss_12_1_10_14", (12, 1, 10, 14)), ("gauss_6_1_6_7", (6, 1, 6, 7))] {
            let mut r = Rng::new(seed);
            assert_eq!(ints(&o[key]), (0..64).map(|_| r.next_gaussian_int(m, s, lo, hi) as i64).collect::<Vec<_>>(), "{key}");
            assert_eq!(o[format!("{key}_counter")].as_i64().unwrap(), r.counter() as i64);
        }
        let mut r = Rng::new(seed);
        let mut l: Vec<i64> = (0..40).collect();
        r.shuffle(&mut l);
        assert_eq!(ints(&o["shuffle40"]), l);
        assert_eq!(ints(&o["unstable_shuffle40"]), l);
        let mut r = Rng::new(seed);
        let mut l: Vec<i64> = vec![5, 3, 9, 1, 1, 8, 2, 7, 3, 0, 6, 4];
        introsort::sort(&mut l);
        r.shuffle(&mut l);
        assert_eq!(ints(&o["stable_shuffle"]), l);
        let mut r = Rng::new(seed);
        let w = [0.4f32, 0.6, 1.0, 0.25, 2.0];
        assert_eq!(ints(&o["weighted"]), (0..32).map(|_| r.weighted_next_index(&w).unwrap() as i64).collect::<Vec<_>>());
        let mut r = Rng::with_counter(seed, 17);
        assert_eq!(o["ff17"].as_i64().unwrap(), r.next_int(1000) as i64);
        // GrabBag with predicate re-rolls
        let mut r = Rng::new(seed);
        let mut bag = sts2_core::dotnet::grabbag::GrabBag::new();
        for i in 0..9i64 {
            bag.add(i, 1.0);
        }
        let mut res = vec![];
        for i in 0..9i64 {
            res.push(bag.grab_and_remove(&mut r, Some(&|x: &i64| x % 2 == (i % 2) || i > 5)).unwrap_or(0));
        }
        assert_eq!(ints(&o["grabbag"]), res);
        assert_eq!(o["grabbag_counter"].as_i64().unwrap(), r.counter() as i64);
    }
    let mut mr = Rng::new(424242);
    let mut h: i64 = 1469598103934665603;
    for _ in 0..200000 {
        h ^= mr.next_gaussian_int(12, 1, 10, 14) as i64;
        h = h.wrapping_mul(1099511628211);
    }
    assert_eq!(g["gauss_mass_fnv"].as_str().unwrap(), h.to_string());
    assert_eq!(g["gauss_mass_counter"].as_i64().unwrap(), mr.counter() as i64);
}

#[test]
fn rng_streams() {
    let g = load("rng.json");
    for o in g["streams"].as_array().unwrap() {
        let s = o["seed_string"].as_str().unwrap();
        let seed = sts2_core::dotnet::hash::seed_from_string(s);
        assert_eq!(o["seed"].as_u64().unwrap() as u32, seed);
        for (k, v) in o.as_object().unwrap() {
            if k == "seed_string" || k == "seed" {
                continue;
            }
            let mut r = Rng::named(seed, k);
            let a = v.as_array().unwrap();
            assert_eq!(a[0].as_u64().unwrap() as u32, r.seed(), "{k}");
            for x in &a[1..] {
                assert_eq!(x.as_i64().unwrap(), r.next_int(1000000) as i64, "{k}");
            }
        }
    }
}

#[test]
fn strings() {
    let g = load("strings.json");
    for p in g["hash"].as_array().unwrap() {
        assert_eq!(p[1].as_i64().unwrap() as i32, deterministic_hash_code(p[0].as_str().unwrap()), "{}", p[0]);
    }
    for p in g["snake"].as_array().unwrap() {
        assert_eq!(p[1].as_str().unwrap(), snake_case(p[0].as_str().unwrap()), "{}", p[0]);
    }
    for p in g["slug"].as_array().unwrap() {
        assert_eq!(p[1].as_str().unwrap(), slugify(p[0].as_str().unwrap()), "{}", p[0]);
    }
}

#[test]
fn sorts() {
    let g = load("bcl.json");
    for case in g["sorts"].as_array().unwrap() {
        let keys = ints(&case["keys"]);
        let mut v: Vec<(i64, i64)> = keys.iter().enumerate().map(|(i, k)| (*k, i as i64)).collect();
        introsort::sort_by(&mut v, |a, b| a.0.cmp(&b.0));
        let tags: Vec<i64> = v.iter().map(|x| x.1).collect();
        assert_eq!(ints(&case["icomparable"]), tags, "n={}", keys.len());
        assert_eq!(ints(&case["comparison"]), tags, "n={} (comparison)", keys.len());
    }
}

#[test]
fn sets() {
    let g = load("bcl.json");
    for case in g["sets"].as_array().unwrap() {
        let mut s: SlotSet<i64> = SlotSet::new();
        for op in case["ops"].as_array().unwrap() {
            let op = ints(op);
            match op[0] {
                0 => {
                    s.insert(op[1]);
                }
                1 => {
                    s.remove(&op[1]);
                }
                _ => s.clear(),
            }
        }
        let got: Vec<i64> = s.iter().copied().collect();
        assert_eq!(ints(&case["hashset_ref"]), got);
        assert_eq!(ints(&case["hashset_int"]), got);
        assert_eq!(ints(&case["dict_keys"]), got);
        let mut c = s.copy_of();
        assert_eq!(ints(&case["copy_order"]), c.iter().copied().collect::<Vec<_>>());
        c.insert(0);
        c.remove(&case["copy_second"].as_i64().unwrap());
        c.insert(999);
        assert_eq!(ints(&case["copy_after"]), c.iter().copied().collect::<Vec<_>>(), "ops={}", case["ops"]);
    }
    for case in g["hpsets"].as_array().unwrap() {
        let lo = case["lo"].as_i64().unwrap();
        let count = case["count"].as_i64().unwrap();
        let mut s: SlotSet<i64> = (lo..lo + count).collect();
        for r in ints(&case["removed"]) {
            s.remove(&r);
        }
        assert_eq!(ints(&case["order"]), s.to_vec());
    }
}

fn parse_dec(s: &str) -> Dec {
    let neg = s.starts_with('-');
    let body = s.trim_start_matches('-');
    Dec::parse_const(body, neg)
}

#[test]
fn decimals() {
    let g = load("bcl.json");
    for p in g["dec_from_float"].as_array().unwrap() {
        let f = f32b(&p[0]);
        assert_eq!(parse_dec(p[1].as_str().unwrap()), Dec::from_f32(f), "f={f:?}");
    }
    for p in g["dec_ops"].as_array().unwrap() {
        let s: Vec<&str> = p.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let (a, b) = (parse_dec(s[0]), parse_dec(s[1]));
        assert_eq!(parse_dec(s[2]), a * b);
        assert_eq!(parse_dec(s[3]), a / b, "{a}/{b}");
        assert_eq!(s[4].parse::<i32>().unwrap(), (a * b / sts2_core::dec!(3)).trunc_i32());
        assert_eq!(s[5].parse::<i32>().unwrap(), (a / b * sts2_core::dec!(1.5) * sts2_core::dec!(0.75)).trunc_i32());
        assert_eq!(parse_dec(s[6]), (a / b).floor());
        assert_eq!(parse_dec(s[7]), (a / b).ceil());
        assert_eq!(parse_dec(s[8]), (a / b).round());
        assert_eq!(s[9].parse::<u32>().unwrap(), (a / b).to_f32().to_bits(), "{a}/{b} to f32");
        assert_eq!(s[10].parse::<u64>().unwrap(), (a / b).to_f64().to_bits(), "{a}/{b} to f64");
    }
}

#[test]
fn rounding_and_sums() {
    let g = load("bcl.json");
    for p in g["rounds"].as_array().unwrap() {
        let x = f64b(&p[0]);
        assert_eq!(f64b(&p[1]).to_bits(), round::round_half_even(x).to_bits());
        assert_eq!(f32b(&p[2]).to_bits(), round::round_half_even_f32(x as f32).to_bits());
        assert_eq!(p[3].as_str().unwrap().parse::<i32>().unwrap(), round::trunc_i32(x));
        assert_eq!(p[4].as_str().unwrap().parse::<i32>().unwrap(), round::round_half_even((x as f32 * 1.6f32) as f64) as i32);
    }
    for case in g["sums"].as_array().unwrap() {
        let w: Vec<f32> = case["w"].as_array().unwrap().iter().map(f32b).collect();
        assert_eq!(f32b(&case["linq_sum"]).to_bits(), linq::sum_f32(w.iter().copied()).to_bits());
        assert_eq!(f32b(&case["linq_sum_selector"]).to_bits(), linq::sum_f32(w.iter().copied()).to_bits());
    }
}

/// `(decimal)double` keeps 15 significant digits (`VarDecFromR8`). Expected values worked out by hand
/// from that algorithm (not produced by the oracle).
#[test]
fn dec_from_f64_rounds_to_15_significant_digits() {
    assert_eq!(Dec::from_f64(0.0), Dec::ZERO);
    assert_eq!(Dec::from_f64(8.0), parse_dec("8"));
    assert_eq!(Dec::from_f64(0.5), parse_dec("0.5"));
    assert_eq!(Dec::from_f64(-0.25), parse_dec("-0.25"));
    assert_eq!(Dec::from_f64(0.1), parse_dec("0.1"));
    assert_eq!(Dec::from_f64(1.0 / 3.0), parse_dec("0.333333333333333"));
    assert_eq!(Dec::from_f64(2f64.powi(49)), parse_dec("562949953421312"));
    // 2^50 has 16 digits: the last one is rounded away.
    assert_eq!(Dec::from_f64(2f64.powi(50)), parse_dec("1125899906842620"));
    assert_eq!(Dec::from_f64(123456789012345678.0), parse_dec("123456789012346000"));
}

/// `decimal % decimal`: the result takes the sign of the dividend.
#[test]
fn dec_remainder() {
    assert_eq!(parse_dec("7") % parse_dec("2"), parse_dec("1"));
    assert_eq!(parse_dec("8") % parse_dec("2"), Dec::ZERO);
    assert_eq!(parse_dec("-7") % parse_dec("2"), parse_dec("-1"));
    assert_eq!(parse_dec("7.5") % parse_dec("2"), parse_dec("1.5"));
}

/// `TakeRandom(count, rng)` is `ToList().UnstableShuffle(rng).Take(count)`: the same draws as a full shuffle.
#[test]
fn rng_take_random_shuffles_everything_then_takes() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    let mut full: Vec<i32> = (0..10).collect();
    a.shuffle(&mut full);
    let taken = b.take_random((0..10).collect::<Vec<i32>>(), 3);
    assert_eq!(taken, full[..3]);
    assert_eq!(a.counter(), b.counter());
    assert!(b.take_random(vec![1, 2, 3], -1).is_empty());
}
