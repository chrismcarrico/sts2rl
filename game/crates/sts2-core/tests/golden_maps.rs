//! Act maps must match the real generator (verbatim decompiled map sources run by `game/oracle`)
//! point for point, including parent/child set enumeration order and RNG consumption.
use serde_json::Value;
use sts2_core::dotnet::hash::seed_from_string;
use sts2_core::dotnet::Rng;
use sts2_core::gen::ActId;
use sts2_core::map::*;

fn coords(m: &ActMap, ids: impl Iterator<Item = PointId>) -> Vec<(i64, i64)> {
    ids.map(|p| (m.p(p).coord.col as i64, m.p(p).coord.row as i64)).collect()
}
fn jc(v: &Value) -> Vec<(i64, i64)> {
    v.as_array().unwrap().iter().map(|c| (c[0].as_i64().unwrap(), c[1].as_i64().unwrap())).collect()
}

#[test]
fn maps_match_oracle() {
    let p = format!("{}/tests/golden/maps.json", env!("CARGO_MANIFEST_DIR"));
    let g: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let cases = g.as_array().unwrap();
    assert!(cases.len() > 500);
    for case in cases {
        let seed_s = case["seed"].as_str().unwrap();
        let act = ActId::from_name(case["act"].as_str().unwrap()).unwrap();
        let act_index = case["act_index"].as_i64().unwrap();
        let asc = case["ascension"].as_u64().unwrap() as u8;
        let ctx = format!("seed={seed_s} act={act:?} asc={asc} replace={}", case["replace_treasure"]);
        let mut rng = Rng::named(seed_from_string(seed_s), &format!("act_{}_map", act_index + 1));
        let params = MapParams {
            act,
            ascension: asc,
            replace_treasure_with_elites: case["replace_treasure"].as_bool().unwrap(),
            has_second_boss: case["second_boss"].as_bool().unwrap(),
            counts_override: None,
            enable_pruning: true,
        };
        let m = generate_standard(&mut rng, &params);
        assert_eq!(case["rows"].as_u64().unwrap() as usize, m.rows, "{ctx}");
        assert_eq!(case["counter"].as_i64().unwrap(), rng.counter() as i64, "rng counter {ctx}");
        assert_eq!(jc(&case["start_points"]), coords(&m, m.start_points.iter().copied()), "start points {ctx}");
        let mut all = m.all_map_points();
        all.push(m.start);
        all.push(m.boss);
        if let Some(sb) = m.second_boss {
            all.push(sb);
        }
        let exp = case["points"].as_array().unwrap();
        assert_eq!(exp.len(), all.len(), "point count {ctx}");
        for (e, &id) in exp.iter().zip(all.iter()) {
            let pt = m.p(id);
            let here = format!("{ctx} point=({},{})", e[0], e[1]);
            assert_eq!((e[0].as_i64().unwrap(), e[1].as_i64().unwrap()), (pt.coord.col as i64, pt.coord.row as i64), "{here}");
            assert_eq!(e[2].as_i64().unwrap(), pt.ty as i64, "type {here}");
            assert_eq!(e[3].as_i64().unwrap() == 1, pt.can_be_modified, "can_be_modified {here}");
            assert_eq!(jc(&e[4]), coords(&m, pt.parents.iter().copied()), "parents {here}");
            assert_eq!(jc(&e[5]), coords(&m, pt.children.iter().copied()), "children {here}");
        }
    }
}

#[test]
fn spoils_maps_match_oracle() {
    let p = format!("{}/tests/golden/spoils_maps.json", env!("CARGO_MANIFEST_DIR"));
    let g: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let cases = g.as_array().unwrap();
    assert!(cases.len() > 200);
    for case in cases {
        let seed_s = case["seed"].as_str().unwrap();
        let act = ActId::from_name(case["act"].as_str().unwrap()).unwrap();
        let asc = case["ascension"].as_u64().unwrap() as u8;
        let ctx = format!("spoils seed={seed_s} act={act:?} asc={asc}");
        let m = sts2_core::map::generate_spoils(seed_from_string(seed_s), act, asc);
        assert_eq!(case["rows"].as_u64().unwrap() as usize, m.rows, "{ctx}");
        assert_eq!(jc(&case["start_points"]), coords(&m, m.start_points.iter().copied()), "start points {ctx}");
        let mut all = m.all_map_points();
        all.push(m.start);
        all.push(m.boss);
        let exp = case["points"].as_array().unwrap();
        assert_eq!(exp.len(), all.len(), "point count {ctx}");
        for (e, &id) in exp.iter().zip(all.iter()) {
            let pt = m.p(id);
            let here = format!("{ctx} point=({},{})", e[0], e[1]);
            assert_eq!((e[0].as_i64().unwrap(), e[1].as_i64().unwrap()), (pt.coord.col as i64, pt.coord.row as i64), "{here}");
            assert_eq!(e[2].as_i64().unwrap(), pt.ty as i64, "type {here}");
            assert_eq!(e[3].as_i64().unwrap() == 1, pt.can_be_modified, "can_be_modified {here}");
            assert_eq!(jc(&e[4]), coords(&m, pt.parents.iter().copied()), "parents {here}");
            assert_eq!(jc(&e[5]), coords(&m, pt.children.iter().copied()), "children {here}");
        }
    }
}
