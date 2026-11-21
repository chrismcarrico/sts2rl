//! Formatter and localization coverage: nothing that reaches the screen may contain raw
//! template braces or BBCode tags, for every piece of content the tables know about.

use ratatui::style::Style;
use sts2::*;
use sts2_tui::fmt::{self, Val, Vars};
use sts2_tui::{loc, text};

fn plain(tpl: &str, vars: &Vars) -> String {
    fmt::format_plain(tpl, vars)
}

fn sandbox_with(deck: Vec<(CardId, u8)>, ch: CharacterId) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("FMT", ch);
    spec.deck = Some(deck);
    Sim::sandbox(&spec)
}

fn deck_desc(id: CardId, upgrades: u8) -> String {
    let sim = sandbox_with(vec![(id, upgrades)], CharacterId::Ironclad);
    let uid = sim.g.players[0].deck[0];
    fmt::plain_text(&text::card_desc(&sim.g, uid, None))
}

#[test]
fn exact_card_texts() {
    assert_eq!(deck_desc(CardId::StrikeIronclad, 0), "Deal 6 damage.");
    assert_eq!(deck_desc(CardId::StrikeIronclad, 1), "Deal 9 damage.");
    assert_eq!(deck_desc(CardId::DefendIronclad, 0), "Gain 5 Block.");
    assert_eq!(deck_desc(CardId::Bash, 0), "Deal 8 damage.\nApply 2 Vulnerable.");
    assert_eq!(deck_desc(CardId::Bash, 1), "Deal 10 damage.\nApply 3 Vulnerable.");
    // `{IfUpgraded:show:ALL cards|a card}` and a trailing keyword line.
    assert!(deck_desc(CardId::Armaments, 0).contains("Upgrade a card in your Hand."));
    assert!(deck_desc(CardId::Armaments, 1).contains("Upgrade ALL cards in your Hand."));
}

#[test]
fn card_names_show_upgrades() {
    let sim = sandbox_with(vec![(CardId::Bash, 0), (CardId::Bash, 1)], CharacterId::Ironclad);
    assert_eq!(text::card_name(&sim.g, sim.g.players[0].deck[0]), "Bash");
    assert_eq!(text::card_name(&sim.g, sim.g.players[0].deck[1]), "Bash+");
}

#[test]
fn formatter_semantics() {
    let v = Vars::new().int("Cards", 1).int("Many", 3).int("Zero", 0).flag("Yes", true).flag("No", false).text("Kind", "Skill").with("Up", Val::Num { value: 9.0, base: 6.0 }).with("Down", Val::Num { value: 4.0, base: 6.0 });
    assert_eq!(plain("Draw {Cards} {Cards:plural:card|cards}.", &v), "Draw 1 card.");
    assert_eq!(plain("Draw {Many} {Many:plural:card|cards}.", &v), "Draw 3 cards.");
    assert_eq!(plain("{Many:plural:a card|{} cards}", &v), "3 cards");
    assert_eq!(plain("{Zero:plural:|| (x{})}{Many:plural:|| (x{})}", &v), " (x3)");
    assert_eq!(plain("{Yes:on|off}/{No:on|off}/{No:only}", &v), "on/off/");
    assert_eq!(plain("{Many:cond:>1?{Many:diff()} Attacks are|Attack is}", &v), "3 Attacks are");
    assert_eq!(plain("{Cards:cond:>1?{Cards:diff()} Attacks are|Attack is}", &v), "Attack is");
    assert_eq!(plain("{Zero:cond:<0?Decreases|Increases}", &v), "Increases");
    assert_eq!(plain("{Kind:choose(Attack|Skill|Power):hit|block|buff|other}", &v), "block");
    assert_eq!(plain("{Kind:choose(Attack|Power):hit|buff|other}", &v), "other");
    assert_eq!(plain("{Kind:choose(Attack):hit|}", &v), "");
    assert_eq!(plain("{Many:energyIcons()}/{Cards:starIcons()}", &v), format!("{0}{0}{0}/{1}", fmt::ENERGY_ICON, fmt::STAR_ICON));
    assert_eq!(plain("{energyPrefix:energyIcons(1)}", &Vars::new().text("energyPrefix", "ironclad")), fmt::ENERGY_ICON);
    assert_eq!(plain("{X:abs()} {Y:percentMore()}% {Z:percentLess()}%", &Vars::new().int("X", -4).with("Y", Val::num(1.25)).with("Z", Val::num(0.75))), "4 25% 25%");
    assert_eq!(plain("{Big:n()} {Big}", &Vars::new().int("Big", 1234567)), "1,234,567 1,234,567");
    assert_eq!(plain("[gold]Block[/gold] [b]x[/b][font_size=18]y[/font_size][sine]z[/sine]", &v), "Block xyz");
    assert_eq!(plain("{Name.StringValue}!", &Vars::new().text("Name", "Bash")), "Bash!");
    // diff(): the previewed value, coloured by comparison with the base value.
    let segs = fmt::format("{Up:diff()} {Down:diff()} {Cards:diff()}", &v, Style::default());
    assert_eq!(fmt::plain_text(&segs), "9 4 1");
    assert_ne!(segs[0].1, Style::default());
    assert_ne!(segs[0].1, segs[2].1);
    // Unknown variables never leak braces.
    assert!(!fmt::has_markup(&plain("{Nope} {Nope:diff()} {Nope:plural:a|b} {Nope:a|b}", &v)));
}

#[test]
fn wrapping_respects_width() {
    let segs = fmt::format("Deal [blue]12[/blue] damage to ALL enemies.\nExhaust.", &Vars::new(), Style::default());
    let lines = fmt::wrap(&segs, 12);
    assert!(lines.len() >= 4);
    for l in &lines {
        assert!(l.width() <= 12, "line too wide: {l:?}");
    }
    let joined: Vec<String> = lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
    assert_eq!(joined.last().unwrap(), "Exhaust.");
}

fn assert_clean(what: &str, s: &str) {
    assert!(!fmt::has_markup(s), "{what}: leftover markup in {s:?}");
}

#[test]
fn every_card_renders_clean_base_and_upgraded() {
    sts2::init();
    let mut missing = 0;
    for &id in CardId::ALL.iter() {
        let max = id.def().max_upgrade.min(1);
        for up in 0..=max {
            let sim = sandbox_with(vec![(id, up)], CharacterId::Ironclad);
            let uid = sim.g.players[0].deck[0];
            let desc = fmt::plain_text(&text::card_desc(&sim.g, uid, None));
            assert_clean(&format!("card {id:?}+{up}"), &desc);
            if desc.contains('?') && !loc::raw("cards", &format!("{}.description", id.slug())).contains('?') {
                missing += 1;
            }
            let name = text::card_name(&sim.g, uid);
            assert!(!name.is_empty());
            assert_clean(&format!("card name {id:?}"), &name);
            assert_clean("cost", &text::card_cost(&sim.g, uid));
        }
    }
    // Cards whose text needs model-specific variables the engine does not expose.
    eprintln!("card descriptions with unresolved variables: {missing}");
    assert!(missing < 40, "too many cards with unresolved variables: {missing}");
}

#[test]
fn every_card_renders_clean_in_combat_hand() {
    sts2::init();
    // In a combat hand the previews run through the damage/block hooks and calculated vars.
    for chunk in CardId::ALL.chunks(8) {
        for ch in [CharacterId::Ironclad, CharacterId::Necrobinder] {
            let mut sim = sandbox_with(chunk.iter().map(|c| (*c, 0)).collect(), ch);
            sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
            let Some(cb) = sim.g.combat.as_deref() else { continue };
            let enemy = cb.enemies.first().copied();
            for &uid in cb.pcs[0].hand.iter().chain(cb.pcs[0].draw.iter()) {
                for target in [None, enemy] {
                    let desc = fmt::plain_text(&text::card_desc(&sim.g, uid, target));
                    assert_clean(&format!("card {:?} in combat", sim.g.card(uid).id), &desc);
                }
            }
        }
    }
}

#[test]
fn every_relic_potion_power_and_misc_renders_clean() {
    sts2::init();
    let sim = sandbox_with(vec![(CardId::StrikeIronclad, 0)], CharacterId::Regent);
    let g = &sim.g;
    for &id in RelicId::ALL.iter() {
        assert!(!text::relic_name(id).is_empty());
        assert_clean(&format!("relic {id:?}"), &fmt::plain_text(&text::relic_desc(g, id)));
        assert_clean(&format!("relic row {id:?}"), &text::event_option(g, &format!("X.pages.INITIAL.options.{}", id.slug()), Some(id), &Default::default()).0);
        assert_clean(&format!("relic event text {id:?}"), &fmt::plain_text(&text::event_option(g, "X.pages.INITIAL.options.NONE", Some(id), &Default::default()).1));
    }
    for &id in PotionId::ALL.iter() {
        assert!(!text::potion_name(id).is_empty());
        assert_clean(&format!("potion {id:?}"), &fmt::plain_text(&text::potion_desc(g, id)));
    }
    for &id in PowerId::ALL.iter() {
        assert!(!text::power_name(id).is_empty(), "power {id:?} has no name");
        assert_clean(&format!("power {id:?}"), &fmt::plain_text(&text::power_desc_static(id)));
    }
    for &id in EnchantmentId::ALL.iter() {
        assert!(!text::enchantment_name(id).is_empty());
        assert_clean(&format!("enchantment {id:?}"), &fmt::plain_text(&text::enchantment_desc(g, id, 2)));
    }
    for &id in AfflictionId::ALL.iter() {
        assert!(!text::affliction_name(id).is_empty());
        assert_clean(&format!("affliction {id:?}"), &fmt::plain_text(&text::affliction_desc(g, id, 2)));
    }
    for &id in MonsterId::ALL.iter() {
        let n = text::monster_name(id);
        assert!(!n.is_empty());
        assert_clean(&format!("monster {id:?}"), &n);
    }
    for &id in EncounterId::ALL.iter() {
        assert_clean(&format!("encounter {id:?}"), &text::encounter_name(id));
    }
    for &id in EventId::ALL.iter() {
        let n = text::event_title(id);
        assert!(!n.is_empty());
        assert_clean(&format!("event {id:?}"), &n);
    }
    for &id in CharacterId::ALL.iter() {
        assert_clean("character", &text::character_name(id));
    }
    for &id in ActId::ALL.iter() {
        assert!(!text::act_name(id).is_empty());
    }
}

#[test]
fn powers_render_clean_on_creatures() {
    sts2::init();
    // Smart descriptions need a live power instance: apply every power to the player and an enemy.
    for chunk in PowerId::ALL.chunks(16) {
        let mut sim = sandbox_with(vec![(CardId::StrikeIronclad, 0); 6], CharacterId::Ironclad);
        sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
        let Some(enemy) = sim.g.combat.as_deref().and_then(|c| c.enemies.first().copied()) else { continue };
        for &id in chunk {
            for who in [CreatureId::PLAYER, enemy] {
                let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut s = sim.clone();
                    s.with_cx(|cx| sts2::core::cmd::power::apply(cx, id, who, sts2::core::dotnet::Dec::from_i32(2), Some(CreatureId::PLAYER), None).map(|_| ()));
                    s
                }));
                // Some powers cannot be applied out of context; those are covered by the static text.
                let Ok(s) = applied else { continue };
                if s.g.combat.is_none() {
                    continue;
                }
                for p in s.g.powers_of(who) {
                    assert_clean(&format!("power {:?}", s.g.power(p).id), &fmt::plain_text(&text::power_desc(&s.g, p)));
                }
            }
        }
    }
}

#[test]
fn every_table_string_formats_clean() {
    // Every string of every embedded table, with no variables supplied at all: placeholders
    // fall back, tags are stripped. This covers every event page and option key, monster move
    // names, intents, keywords, UI strings.
    let empty = Vars::new();
    let mut n = 0;
    for name in loc::table_names() {
        for (k, v) in loc::table(name) {
            assert_clean(&format!("{name}:{k}"), &plain(v, &empty));
            n += 1;
        }
    }
    assert!(n > 5000, "tables look incomplete: {n} strings");
    for k in ["cards", "relics", "powers", "potions", "monsters", "events", "orbs", "intents"] {
        assert!(!loc::table(k).is_empty(), "table {k} is empty");
    }
}

#[test]
fn event_pages_and_options_render() {
    sts2::init();
    let sim = Sim::new_run("EVT", CharacterId::Silent, 0);
    let g = &sim.g;
    let (mut pages, mut options) = (0, 0);
    for k in loc::table("events").keys() {
        if k.contains(".options.") && k.ends_with(".title") {
            let key = k.trim_end_matches(".title");
            let (title, desc) = text::event_option(g, key, None, &Default::default());
            assert!(!title.is_empty(), "{key}");
            assert_clean(key, &title);
            assert_clean(key, &fmt::plain_text(&desc));
            options += 1;
        } else if k.contains(".pages.") && k.ends_with(".description") && !k.contains(".options.") {
            let body = fmt::plain_text(&text::event_page(g, k));
            assert!(!body.is_empty(), "{k}");
            assert_clean(k, &body);
            pages += 1;
        }
    }
    assert!(pages > 150 && options > 150, "pages={pages} options={options}");
    // Neow has no page text in the tables: the epithet is shown instead.
    let (req, _) = sim.pending_choice().unwrap();
    let body = fmt::plain_text(&text::event_page(g, req.page.as_deref().unwrap()));
    assert!(body.contains("Neow"), "{body}");
}

#[test]
fn unknown_content_falls_back_to_the_slug() {
    assert_eq!(loc::humanize("SOME_NEW_THING"), "Some New Thing");
    assert_eq!(text::move_name(MonsterId::BigDummy, "TOTALLY_NEW_MOVE"), "Totally New");
    sts2::init();
    let sim = Sim::new_run("EVT", CharacterId::Silent, 0);
    // An event option and page with no table entry.
    let (title, desc) = text::event_option(&sim.g, "NEW_EVENT.pages.INITIAL.options.TAKE_THE_THING", None, &Default::default());
    assert_eq!(title, "Take The Thing");
    assert!(desc.is_empty());
    assert!(loc::get("events", "NEW_EVENT.pages.INITIAL.description").is_none());
    let _ = text::event_page(&sim.g, "NEW_EVENT.pages.INITIAL.description");
}
