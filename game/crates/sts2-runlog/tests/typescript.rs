//! Writes the run-log types as TypeScript for the dashboard: `dashboard/web/src/schema.gen.ts`.
//! Run with `cargo test -p sts2-runlog --features ts`; commit the result.
#![cfg(feature = "ts")]

use sts2_runlog::*;
use ts_rs::{Config, TS};

fn decl<T: TS>(cfg: &Config) -> String {
    format!("export {}", T::decl(cfg))
}

#[test]
fn export_typescript() {
    // JSON numbers are JavaScript numbers.
    let cfg = Config::new().with_large_int("number");
    let decls = [
        decl::<Manifest>(&cfg),
        decl::<BatchSpec>(&cfg),
        decl::<BatchStatus>(&cfg),
        decl::<IndexEntry>(&cfg),
        decl::<RunDoc>(&cfg),
        decl::<RunHeader>(&cfg),
        decl::<PolicyInfo>(&cfg),
        decl::<Augment>(&cfg),
        decl::<RunSummary>(&cfg),
        decl::<Death>(&cfg),
        decl::<PlayerEnd>(&cfg),
        decl::<ActMap>(&cfg),
        decl::<MapPoint>(&cfg),
        decl::<PathStep>(&cfg),
        decl::<Floor>(&cfg),
        decl::<PlayerState>(&cfg),
        decl::<DeckCard>(&cfg),
        decl::<RelicState>(&cfg),
        decl::<Changes>(&cfg),
        decl::<Item>(&cfg),
        decl::<Decision>(&cfg),
        decl::<OptionInfo>(&cfg),
        decl::<StepInfo>(&cfg),
        decl::<PolicyOutput>(&cfg),
        decl::<Step>(&cfg),
        decl::<Combat>(&cfg),
        decl::<CombatPlayer>(&cfg),
        decl::<CreatureInfo>(&cfg),
        decl::<CombatAction>(&cfg),
        decl::<ChoiceCtx>(&cfg),
        decl::<CombatState>(&cfg),
        decl::<CombatPlayerState>(&cfg),
        decl::<Piles>(&cfg),
        decl::<HandCard>(&cfg),
        decl::<CreatureState>(&cfg),
        decl::<PowerState>(&cfg),
        decl::<IntentState>(&cfg),
        decl::<OrbState>(&cfg),
        decl::<Event>(&cfg),
        decl::<Source>(&cfg),
        decl::<SourceStat>(&cfg),
        decl::<Ev>(&cfg),
        decl::<Glossary>(&cfg),
        decl::<Entry>(&cfg),
    ];
    let mut out = String::from("// Generated from game/crates/sts2-runlog/src/schema.rs by `cargo test -p sts2-runlog --features ts`.\n// Do not edit.\n\n");
    out.push_str(&format!("export const SCHEMA_VERSION = {SCHEMA_VERSION};\n\n"));
    out.push_str("export type JsonValue = number | string | boolean | null | Array<JsonValue> | { [key in string]?: JsonValue };\n\n");
    for d in decls {
        out.push_str(&d);
        out.push_str("\n\n");
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../dashboard/web/src/schema.gen.ts");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, out).unwrap();
}
