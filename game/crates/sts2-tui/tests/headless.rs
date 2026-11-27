//! Headless play: whole runs driven through the key handler and rendered with
//! `ratatui::backend::TestBackend`, no real terminal involved.
//!
//! At every step:
//! - the frame is rendered at 80x24, 120x40 and 200x60;
//! - the set of actions reachable through key presses (a breadth-first search over the
//!   focus state) must equal `Sim::legal_actions()`;
//! - the random agent's action is then performed by replaying the key path found for it.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use sts2::core::dotnet::Rng;
use sts2::*;
use sts2_tui::app::{buffer_text, App, CHARACTERS};
use sts2_tui::model::{Screen, ScreenKind};
use sts2_tui::render;
use sts2_tui::ui::{nav_key, Effects, Key, Mode, Nav, PopupKind};

const SIZES: [(u16, u16); 3] = [(80, 24), (120, 40), (200, 60)];

/// The keys that play the game (inspector and application keys are exercised separately).
fn play_keys() -> Vec<Key> {
    let mut keys = vec![Key::Up, Key::Down, Key::Left, Key::Right, Key::Enter, Key::Esc, Key::Tab, Key::BackTab, Key::Home, Key::End];
    for c in "0123456789ecnthjkl ".chars() {
        keys.push(Key::Char(c));
    }
    keys
}

fn action_key(a: &Action) -> String {
    format!("{a:?}")
}

/// Breadth-first search over the focus state: every action some key sequence produces, with
/// the shortest sequence producing it.
fn reachable(sim: &Sim, screen: &Screen, start: &Nav) -> HashMap<String, (Action, Vec<Key>)> {
    let keys = play_keys();
    let mut found: HashMap<String, (Action, Vec<Key>)> = HashMap::new();
    // States differ by focused region, the cursor in it, and the mode; the cursors of the
    // other regions only matter once their region is focused.
    let sig = |n: &Nav| (n.region, n.cursor(), n.mode.clone());
    let mut seen: HashSet<(usize, usize, Mode)> = HashSet::new();
    let mut queue: VecDeque<(Nav, Vec<Key>)> = VecDeque::new();
    seen.insert(sig(start));
    queue.push_back((start.clone(), Vec::new()));
    while let Some((nav, path)) = queue.pop_front() {
        for &k in &keys {
            let mut next = nav.clone();
            let mut fx = Effects::default();
            let out = nav_key(sim, screen, &mut next, k, &mut fx);
            assert!(fx.request.is_none(), "a play key raised an application request");
            let mut p = path.clone();
            p.push(k);
            if let Some(a) = out {
                found.entry(action_key(&a)).or_insert((a, p));
                continue;
            }
            // Detail popups opened by `enter` on an inert entry are leaves here.
            if !next.popups.is_empty() {
                continue;
            }
            if seen.insert(sig(&next)) {
                queue.push_back((next, p));
            }
        }
        assert!(seen.len() < 20_000, "focus state space explodes");
    }
    found
}

fn render_all(app: &App, what: &str) {
    for (w, h) in SIZES {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| render::draw(f, &app.sim, &app.ui)).unwrap();
        let text = buffer_text(term.backend().buffer());
        assert!(!text.trim().is_empty(), "{what}: empty frame at {w}x{h}");
        assert!(!sts2_tui::fmt::has_markup(&strip_ui_brackets(&text)), "{what}: raw markup on screen at {w}x{h}:\n{text}");
    }
}

/// The UI itself draws `[Button (k)]`, `[x]`, `( )` and `[1/20]`; only letters-only tags
/// such as `[gold]` would be leaked markup, and no UI chrome looks like that except buttons,
/// which always contain a space or a parenthesis.
fn strip_ui_brackets(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(len) = chars[i + 1..].iter().position(|c| *c == ']' || *c == '\n') {
                let body: String = chars[i + 1..i + 1 + len].iter().collect();
                // Potion names and one-word buttons are drawn in brackets by the UI itself.
                if chars[i + 1 + len] == ']' && (body.contains(' ') || body.contains('(') || body == "x" || body.chars().next().is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())) {
                    i += len + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Opens and walks the inspectors at the current state; they must never act on the game.
fn poke_inspectors(app: &mut App, rng: &mut Rng, what: &str) {
    let openers = ['d', 'r', 'p', 'm', '?', 'o', 'w', 'g', 'x', 'i'];
    let before = app.sim.state_hash();
    let nav_before = app.ui.nav.clone();
    let opener = openers[rng.next_int(openers.len() as i32) as usize];
    let mut keys = vec![Key::Char(opener)];
    let moves = [Key::Down, Key::Down, Key::Up, Key::PageDown, Key::End, Key::Home, Key::Enter, Key::Char('i'), Key::Down, Key::Esc];
    for _ in 0..rng.next_int(6) {
        keys.push(moves[rng.next_int(moves.len() as i32) as usize]);
    }
    for k in keys {
        let had_popup = !app.ui.nav.popups.is_empty();
        let a = app.ui.handle_key(&app.sim, k);
        if had_popup {
            assert!(a.is_none(), "{what}: a key pressed inside a popup acted on the game: {k:?} -> {a:?}");
        } else if let Some(a) = a {
            // Only possible for `enter`/`i`-style keys after the popup closed; never apply it.
            assert!(app.ui.legal.contains(&a), "{what}: illegal action {a:?}");
        }
        render_all(app, what);
    }
    // Close whatever is still open.
    for _ in 0..8 {
        if app.ui.nav.popups.is_empty() {
            break;
        }
        assert!(app.ui.handle_key(&app.sim, Key::Esc).is_none());
    }
    assert!(app.ui.nav.popups.is_empty(), "{what}: popups do not close");
    assert_eq!(app.sim.state_hash(), before, "{what}: inspecting changed the game");
    app.ui.request = None;
    app.ui.nav = nav_before;
}

struct Stats {
    steps: u64,
    screens: BTreeSet<String>,
}

/// Plays `app` to the end (or `max_steps`) with uniformly random legal actions, every one of
/// them entered as key presses.
fn play(app: &mut App, agent_seed: u32, max_steps: u64, what: &str, stats: &mut Stats) {
    let mut rng = Rng::new(agent_seed);
    let mut n = 0u64;
    loop {
        let what = format!("{what} step {n}");
        render_all(app, &what);
        let legal: Vec<Action> = app.sim.clone().legal_actions().to_vec();
        assert_eq!(legal, app.ui.legal, "{what}: cached legal actions are stale");
        stats.screens.insert(match app.ui.screen.kind {
            ScreenKind::Choice(k) => format!("{k:?}"),
            k => format!("{k:?}").split([' ', '{']).next().unwrap().to_string(),
        });
        // Every legal action has a proper entry: the raw fallback row never shows up.
        if let Some((_, r)) = app.ui.screen.region(sts2_tui::model::RegionKind::Other) {
            panic!("{what}: raw action buttons {:?} on {:?}", r.entries.iter().map(|e| &e.thing).collect::<Vec<_>>(), app.ui.screen.kind);
        }
        if app.ui.screen.region(sts2_tui::model::RegionKind::Potions).is_some() {
            if let ScreenKind::Choice(k) = app.ui.screen.kind {
                stats.screens.insert(format!("Potions@{k:?}"));
            }
        }
        if legal.iter().any(|a| matches!(a, Action::Deselect { .. })) {
            stats.screens.insert("Deselect".to_string());
        }
        let found = reachable(&app.sim, &app.ui.screen, &app.ui.nav);
        let want: BTreeSet<String> = legal.iter().map(action_key).collect();
        let got: BTreeSet<String> = found.keys().cloned().collect();
        assert_eq!(got, want, "{what}: actions reachable through the keys differ from legal_actions() in {:?}", app.sim.context());
        if legal.is_empty() || n >= max_steps {
            break;
        }
        if n % 7 == 3 {
            poke_inspectors(app, &mut rng, &what);
        }
        let choice = legal[rng.next_int(legal.len() as i32) as usize];
        let (_, path) = &found[&action_key(&choice)];
        // A shadow simulator stepped directly must agree with the one driven by keys.
        let mut shadow = app.sim.clone();
        shadow.step(choice);
        let (last, prefix) = path.split_last().expect("non-empty key path");
        for k in prefix {
            assert!(app.ui.handle_key(&app.sim, *k).is_none(), "{what}: {k:?} acted early on the way to {choice:?}");
            assert!(app.ui.request.is_none());
        }
        // Mid-path frames (target mode, menus) must render too.
        if !prefix.is_empty() {
            render_all(app, &what);
        }
        app.on_key(*last);
        assert_eq!(app.sim.state_hash(), shadow.state_hash(), "{what}: keys {path:?} did not perform {choice:?}");
        n += 1;
    }
    stats.steps += n;
    // The log names every creature, also those that have left combat.
    for l in app.ui.log.iter() {
        let t = sts2_tui::fmt::plain_text(l);
        assert!(!t.starts_with('?') && !t.contains(" on ?"), "{what}: unnamed creature in the log: {t}");
    }
}

fn run_character(ch: CharacterId, runs: u32) -> Stats {
    sts2::init();
    let mut stats = Stats { steps: 0, screens: BTreeSet::new() };
    for i in 0..runs {
        let seed = format!("TUI{}{i}", ch.name().to_uppercase());
        let asc = [0u8, 10, 5][i as usize % 3];
        let mut sim = Sim::new_run(&seed, ch, asc);
        // Random play dies on the first floors; half of the runs get enough HP to see the whole game.
        let deep = i % 2 == 1;
        if deep {
            sim.debug_set_player_hp(2_000_000);
        }
        let mut app = App::new(sim, "unused.save".into());
        play(&mut app, 0xA11CE + i, if deep { 1500 } else { 2500 }, &format!("{ch:?} seed {seed} A{asc}"), &mut stats);
    }
    eprintln!("{ch:?}: {runs} runs, {} steps, screens seen: {:?}", stats.steps, stats.screens);
    assert!(stats.steps > 50, "{ch:?}: the runs were suspiciously short");
    for s in ["Map", "Event", "Combat", "Rewards", "CardReward", "Shop", "RestSite"] {
        assert!(stats.screens.contains(s), "{ch:?}: never saw the {s} screen");
    }
    assert!(stats.screens.iter().any(|s| s.starts_with("Potions@")), "{ch:?}: never held a potion on a room screen");
    stats
}

#[test]
fn random_agent_ironclad() {
    run_character(CharacterId::Ironclad, 8);
}
#[test]
fn random_agent_silent() {
    run_character(CharacterId::Silent, 8);
}
#[test]
fn random_agent_defect() {
    run_character(CharacterId::Defect, 8);
}
#[test]
fn random_agent_necrobinder() {
    run_character(CharacterId::Necrobinder, 8);
}
#[test]
fn random_agent_regent() {
    run_character(CharacterId::Regent, 8);
}

/// Unusual terminal sizes (tiny, narrow, huge) must not panic anywhere, popups included.
#[test]
fn odd_terminal_sizes_do_not_panic() {
    sts2::init();
    let sizes = [(1u16, 1u16), (10, 3), (20, 6), (30, 8), (40, 10), (60, 15), (80, 12), (33, 60), (100, 20), (300, 100)];
    let draw = |app: &App| {
        for (w, h) in sizes {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            term.draw(|f| render::draw(f, &app.sim, &app.ui)).unwrap();
        }
    };
    let mut apps = vec![
        App::new(Sim::new_run("ODD", CharacterId::Necrobinder, 3), "unused.save".into()),
        sandbox(CharacterId::Defect, "ODD", None, vec![PotionId::FirePotion, PotionId::BlockPotion], SandboxCombat::Encounter(EncounterId::NibbitsNormal)),
        sandbox(CharacterId::Necrobinder, "ODD2", None, vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy; 4])),
    ];
    for app in apps.iter_mut() {
        let mut n = 0;
        loop {
            draw(app);
            if n % 5 == 0 {
                for opener in ['d', 'r', 'p', 'm', '?', 'o', 'w', 'g', 'x', 'i', 'q'] {
                    app.ui.handle_key(&app.sim, Key::Char(opener));
                    draw(app);
                    app.ui.handle_key(&app.sim, Key::Enter);
                    draw(app);
                    for _ in 0..3 {
                        app.ui.handle_key(&app.sim, Key::Esc);
                    }
                    app.ui.request = None;
                }
                // Target mode and menus.
                for keys in [[Key::Char('1'), Key::Right], [Key::Char('p'), Key::Enter]] {
                    for k in keys {
                        if let Some(a) = app.ui.handle_key(&app.sim, k) {
                            app.apply(a);
                        }
                        draw(app);
                    }
                    app.ui.handle_key(&app.sim, Key::Esc);
                    app.ui.handle_key(&app.sim, Key::Esc);
                }
            }
            n += 1;
            if !app.agent_step() || n > 600 {
                break;
            }
        }
        draw(app);
    }
}

#[test]
fn all_five_characters_are_covered() {
    assert_eq!(CHARACTERS.len(), 5);
    let set: BTreeSet<&str> = CHARACTERS.iter().map(|c| c.name()).collect();
    assert_eq!(set.len(), 5);
}

fn sandbox(ch: CharacterId, seed: &str, deck: Option<Vec<(CardId, u8)>>, potions: Vec<PotionId>, combat: SandboxCombat) -> App {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, ch);
    spec.deck = deck;
    spec.potions = potions;
    let mut sim = Sim::sandbox(&spec);
    sim.start_combat(combat);
    App::new(sim, "unused.save".into())
}

#[test]
fn sandbox_combats_play_through_the_keys() {
    let mut stats = Stats { steps: 0, screens: BTreeSet::new() };
    for (i, ch) in [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Regent, CharacterId::Necrobinder].into_iter().enumerate() {
        for (j, combat) in [SandboxCombat::Encounter(EncounterId::NibbitsWeak), SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy])].into_iter().enumerate() {
            let potions = vec![PotionId::ALL[(i * 7 + j * 3) % PotionId::COUNT], PotionId::ALL[(i * 11 + j * 5 + 1) % PotionId::COUNT]];
            let mut app = sandbox(ch, &format!("SBX{i}{j}"), None, potions, combat);
            assert_eq!(app.ui.screen.kind, ScreenKind::Combat);
            play(&mut app, 77 + i as u32, 400, &format!("sandbox {ch:?} #{j}"), &mut stats);
        }
    }
    assert!(stats.screens.contains("Combat"));
    eprintln!("sandbox: {} steps, screens {:?}", stats.steps, stats.screens);
}

#[test]
fn targeted_card_enters_target_selection() {
    let deck = vec![(CardId::StrikeIronclad, 0); 5];
    let mut app = sandbox(CharacterId::Ironclad, "TGT", Some(deck), vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    let enemies = app.sim.g.combat().enemies.clone();
    assert_eq!(enemies.len(), 2);
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Strike"), "{frame}");
    assert!(frame.contains("Deal 6 damage."), "{frame}");
    assert!(frame.contains("Energy 3/3"), "{frame}");
    // `1` picks the first card: a targeted card does not act yet.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('1')), None);
    assert_eq!(app.ui.nav.mode, Mode::Target { menu: None, cursor: 0 });
    assert_eq!(app.ui.nav.aimed(&app.ui.screen), Some(enemies[0]));
    assert!(app.frame_text(80, 24).contains("TARGET"));
    // Escape backs out; right moves to the second enemy; enter plays the card on it.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Esc), None);
    assert_eq!(app.ui.nav.mode, Mode::Normal);
    assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
    assert_eq!(app.ui.handle_key(&app.sim, Key::Right), None);
    assert_eq!(app.ui.nav.aimed(&app.ui.screen), Some(enemies[1]));
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::PlayCard { hand: 0, target: Some(enemies[1]) }));
    let hp = app.sim.g.creature(enemies[1]).hp;
    app.apply(a.unwrap());
    assert_eq!(app.sim.g.creature(enemies[1]).hp, hp - 6);
    assert_eq!(app.sim.g.combat().pcs[0].energy, 2);
    assert!(app.ui.log.iter().any(|l| sts2_tui::fmt::plain_text(l).contains("You play Strike")), "combat log was not fed");
    // `e` ends the turn.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('e')), Some(Action::EndTurn));
}

#[test]
fn previewed_numbers_follow_powers_and_target() {
    let deck = vec![(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)];
    let mut app = sandbox(CharacterId::Ironclad, "PRV", Some(deck), vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let enemy = app.sim.g.combat().enemies[0];
    let dec = sts2::core::dotnet::Dec::from_i32;
    app.sim.with_cx(|cx| sts2::core::cmd::power::apply(cx, PowerId::StrengthPower, CreatureId::PLAYER, dec(3), Some(CreatureId::PLAYER), None).map(|_| ()));
    app.sim.with_cx(|cx| sts2::core::cmd::power::apply(cx, PowerId::VulnerablePower, enemy, dec(2), Some(CreatureId::PLAYER), None).map(|_| ()));
    app.ui.sync(&mut app.sim);
    let g = &app.sim.g;
    let strike = g.combat().pcs[0].hand.iter().copied().find(|c| g.card(*c).id == CardId::StrikeIronclad).unwrap();
    let plain = |t| sts2_tui::fmt::plain_text(&sts2_tui::text::card_desc(g, strike, t));
    assert_eq!(plain(None), "Deal 9 damage.", "Strength applies without a target");
    assert_eq!(plain(Some(enemy)), "Deal 13 damage.", "Vulnerable applies on the hovered target");
    let frame = app.frame_text(200, 60);
    assert!(frame.contains("Strength 3") && frame.contains("Vulnerable 2"), "{frame}");
}

#[test]
fn potions_open_a_menu_with_use_and_discard() {
    let mut app = sandbox(CharacterId::Ironclad, "POT", None, vec![PotionId::FirePotion, PotionId::BlockPotion], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let legal = app.ui.legal.clone();
    assert!(legal.contains(&Action::DiscardPotion { slot: 0 }));
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('p')), None);
    assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
    assert!(matches!(app.ui.nav.mode, Mode::Menu { cursor: 0 }));
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Discard"), "{frame}");
    // The last menu row is Discard.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Up), None);
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::DiscardPotion { slot: 0 }));
    app.apply(a.unwrap());
    assert!(app.sim.g.players[0].potions[0].is_none());
}

#[test]
fn inspectors_open_everywhere_and_never_act() {
    sts2::init();
    let mut app = App::new(Sim::new_run("INSPECT", CharacterId::Defect, 0), "unused.save".into());
    for (key, kind) in [('d', PopupKind::Deck), ('r', PopupKind::Relics), ('p', PopupKind::Potions), ('?', PopupKind::Help), ('o', PopupKind::Log)] {
        assert_eq!(app.ui.handle_key(&app.sim, Key::Char(key)), None);
        assert_eq!(app.ui.nav.popups.last().map(|p| p.kind.clone()), Some(kind), "{key}");
        render_all(&app, "inspector");
        // Enter on a list row opens its detail popup; escape closes one level at a time.
        assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
        render_all(&app, "inspector detail");
        while !app.ui.nav.popups.is_empty() {
            assert_eq!(app.ui.handle_key(&app.sim, Key::Esc), None);
        }
    }
    let frame = {
        app.ui.handle_key(&app.sim, Key::Char('d'));
        app.frame_text(120, 40)
    };
    assert!(frame.contains("Deck (") && frame.contains("Strike"), "{frame}");
    app.ui.handle_key(&app.sim, Key::Esc);
    // The map inspector is available once a map exists.
    let first = app.ui.legal[0];
    app.apply(first);
    while app.sim.context() != Context::Map {
        let a = app.ui.legal[0];
        app.apply(a);
    }
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Legend"), "{frame}");
    assert!(frame.contains("Select a Starting Room") || frame.contains("Map"), "{frame}");
}

#[test]
fn save_load_and_quit_keys() {
    sts2::init();
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tui-test.save");
    let mut app = App::new(Sim::new_run("SAVE", CharacterId::Regent, 2), path.clone());
    app.on_key(Key::Char('S'));
    assert!(app.ui.message.as_deref().unwrap_or("").starts_with("Game saved"), "{:?}", app.ui.message);
    let saved = app.sim.state_hash();
    let a = app.ui.legal[0];
    app.apply(a);
    assert_ne!(app.sim.state_hash(), saved);
    app.on_key(Key::Char('L'));
    assert_eq!(app.sim.state_hash(), saved);
    render_all(&app, "after load");
    // Quit asks first.
    app.on_key(Key::Char('q'));
    assert!(!app.quit);
    app.on_key(Key::Char('n'));
    assert!(!app.quit && app.ui.nav.popups.is_empty());
    app.on_key(Key::Char('q'));
    app.on_key(Key::Char('y'));
    assert!(app.quit);
    let _ = std::fs::remove_file(path);
}

#[test]
fn program_arguments() {
    use sts2_tui::app::{new_sim, parse_args};
    let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    let o = parse_args(args("--seed ABC --character silent --ascension 7 --agent random --delay 5")).unwrap();
    assert_eq!((o.seed.as_deref(), o.character, o.ascension, o.agent, o.delay_ms), (Some("ABC"), CharacterId::Silent, 7, true, 5));
    assert!(parse_args(args("--character bob")).is_err());
    assert!(parse_args(args("--ascension 11")).is_err());
    assert!(parse_args(args("--agent smart")).is_err());
    assert!(parse_args(args("--bogus")).is_err());
    let sim = new_sim(&o).unwrap();
    assert_eq!(sim.g.players[0].character, CharacterId::Silent);
    assert_eq!(sim.g.ascension, 7);
    // Without --seed a random seed is chosen and shown in the top bar.
    let o = parse_args(args("--character regent")).unwrap();
    let app = App::new(new_sim(&o).unwrap(), o.save.clone());
    assert!(!app.sim.g.seed_string.is_empty());
    assert!(app.frame_text(120, 40).contains(&format!("Seed {}", app.sim.g.seed_string)));
    // Sandbox by encounter or monster name.
    let o = parse_args(args("--sandbox nibbits_weak --character defect")).unwrap();
    assert_eq!(new_sim(&o).unwrap().context(), Context::CombatPlay);
    let o = parse_args(args("--sandbox BigDummy")).unwrap();
    assert_eq!(new_sim(&o).unwrap().g.combat().enemies.len(), 1);
    assert!(new_sim(&parse_args(args("--sandbox nothing")).unwrap()).is_err());
    // --hp: a debug start with plenty of health, in a run and in a sandbox fight.
    let o = parse_args(args("--seed ABC --hp 5000")).unwrap();
    let sim = new_sim(&o).unwrap();
    assert_eq!((sim.g.creatures[0].hp, sim.g.creatures[0].max_hp), (5000, 5000));
    let mut same = new_sim(&parse_args(args("--seed ABC")).unwrap()).unwrap();
    assert_eq!(sim.pending_choice().map(|(r, _)| r.clone()), same.pending_choice().map(|(r, _)| r.clone()));
    assert_eq!(sim.list_legal_actions(), same.legal_actions().to_vec());
    let o = parse_args(args("--sandbox BigDummy --hp 300")).unwrap();
    assert_eq!(new_sim(&o).unwrap().g.creatures[0].hp, 300);
    assert!(parse_args(args("--hp 0")).is_err() && parse_args(args("--hp x")).is_err());
}

#[test]
fn agent_mode_plays_a_run_to_the_end() {
    sts2::init();
    let mut app = App::new(Sim::new_run("AGENT", CharacterId::Ironclad, 0), "unused.save".into());
    app.ui.agent = true;
    let mut n = 0;
    while app.agent_step() {
        n += 1;
        if n % 25 == 0 {
            render_all(&app, "agent");
        }
        assert!(n < 200_000, "the run does not end");
    }
    assert!(matches!(app.sim.context(), Context::RunOver { .. }));
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("AGENT"));
    assert!(frame.contains("Floors Climbed") && frame.contains("Seed: "), "{frame}");
}

/// Plays with the first legal action until `pred` holds (or the run ends).
fn advance_until(app: &mut App, pred: impl Fn(&App) -> bool) -> bool {
    for _ in 0..5000 {
        if pred(app) {
            return true;
        }
        let Some(a) = app.ui.legal.first().copied() else { return false };
        app.apply(a);
    }
    false
}

#[test]
fn potions_have_a_menu_on_the_map() {
    sts2::init();
    let mut found = false;
    for i in 0..30 {
        let mut app = App::new(Sim::new_run(&format!("MAPPOT{i}"), CharacterId::Ironclad, 0), "unused.save".into());
        let hit = advance_until(&mut app, |a| a.ui.screen.kind == ScreenKind::Map && a.ui.legal.iter().any(|x| matches!(x, Action::DiscardPotion { .. })));
        if !hit {
            continue;
        }
        found = true;
        assert!(app.ui.screen.region(sts2_tui::model::RegionKind::Other).is_none(), "raw action buttons on the map");
        let frame = app.frame_text(120, 40);
        assert!(frame.contains("Potions ["), "{frame}");
        let slot = app.sim.g.players[0].potions.iter().position(|p| p.is_some()).unwrap() as u8;
        assert_eq!(app.ui.handle_key(&app.sim, Key::Char('p')), None);
        assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
        assert!(matches!(app.ui.nav.mode, Mode::Menu { .. }));
        assert!(app.frame_text(120, 40).contains("Discard"));
        assert_eq!(app.ui.handle_key(&app.sim, Key::Up), None);
        assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), Some(Action::DiscardPotion { slot }));
        break;
    }
    assert!(found, "no run reached the map holding a potion");
}

#[test]
fn card_reward_alternatives_are_selectable() {
    sts2::init();
    let mut app = App::new(Sim::new_run("ALT1", CharacterId::Silent, 0), "unused.save".into());
    // Prefer opening card rewards over proceeding.
    let mut ok = false;
    for _ in 0..3000 {
        if app.ui.screen.kind == ScreenKind::Choice(sts2::core::exec::SelectKind::CardReward) {
            ok = true;
            break;
        }
        let pick = app.ui.legal.iter().copied().rfind(|a| matches!(a, Action::Select { .. })).or(app.ui.legal.first().copied());
        let Some(a) = pick else { break };
        app.apply(a);
    }
    assert!(ok, "no card reward reached");
    let (req, _) = app.sim.pending_choice().unwrap();
    let skip = req.items.iter().position(|i| matches!(i, sts2::core::exec::ChoiceItem::CardRewardAlt(_))).expect("an alternative") as u16;
    assert!(app.ui.legal.contains(&Action::Select { idx: skip }));
    let (_, region) = app.ui.screen.region(sts2_tui::model::RegionKind::Options).unwrap();
    assert_eq!(region.entries[skip as usize].act, sts2_tui::model::Act::Do(Action::Select { idx: skip }));
    assert!(app.frame_text(100, 30).contains("Skip"));
}

// ------------------------------------------------------------------ engine features added after the first version

use sts2::core::exec::{Board, BoardCell, BoardTool, ChoiceItem, SelectKind as SK};
use sts2::core::run::types::Reward;
use sts2_tui::model::{Act, RegionKind, Thing};

/// A run that has reached the map (Neow answered with the first options), with plenty of HP.
fn run_at_map(seed: &str, ch: CharacterId) -> App {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, 0);
    sim.debug_set_player_hp(2_000_000);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    App::new(sim, "unused.save".into())
}

/// Puts `p` on the belt, also while a choice is pending.
fn give_potion(app: &mut App, p: PotionId) {
    assert!(app.sim.debug_give_potion(p), "no free potion slot");
    app.ui.sync(&mut app.sim);
}

fn slot_of(app: &App, p: PotionId) -> u8 {
    app.sim.g.players[0].potions.iter().position(|x| x.as_ref().is_some_and(|x| x.id == p)).expect("potion held") as u8
}

/// Focuses the potion `p` with `p` + arrows and opens its menu.
fn open_potion_menu(app: &mut App, p: PotionId) {
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('p')), None);
    let (ri, region) = app.ui.screen.region(RegionKind::Potions).expect("a potion belt");
    assert_eq!(app.ui.nav.region, ri);
    let i = region.entries.iter().position(|e| e.thing == Thing::Potion(p)).expect("potion entry");
    assert_eq!(app.ui.handle_key(&app.sim, Key::Home), None);
    for _ in 0..i {
        assert_eq!(app.ui.handle_key(&app.sim, Key::Right), None);
    }
    assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
    assert!(matches!(app.ui.nav.mode, Mode::Menu { .. }), "no menu for {p:?}: {:?}", app.ui.nav.entry(&app.ui.screen));
}

#[test]
fn potion_menu_on_a_rewards_screen() {
    let mut app = run_at_map("POTREW", CharacterId::Ironclad);
    give_potion(&mut app, PotionId::BlockPotion);
    give_potion(&mut app, PotionId::FruitJuice);
    app.sim.debug_offer_rewards(vec![Reward::gold(25)]);
    app.ui.sync(&mut app.sim);
    assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Rewards));
    assert!(app.ui.screen.region(RegionKind::Other).is_none(), "raw action buttons on the rewards screen");
    let juice = slot_of(&app, PotionId::FruitJuice);
    let block = slot_of(&app, PotionId::BlockPotion);
    // Fruit Juice can be drunk anywhere; a combat-only potion can only be discarded here.
    assert!(app.ui.legal.contains(&Action::UsePotion { slot: juice, target: Some(CreatureId::PLAYER) }), "{:?}", app.ui.legal);
    assert!(!app.ui.legal.iter().any(|a| matches!(a, Action::UsePotion { slot, .. } if *slot == block)));
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Potions [") && frame.contains("Fruit Juice"), "{frame}");
    render_all(&app, "rewards with potions");
    open_potion_menu(&mut app, PotionId::BlockPotion);
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Discard") && !frame.contains("1 Drink"), "{frame}");
    assert_eq!(app.ui.handle_key(&app.sim, Key::Esc), None);
    assert_eq!(app.ui.nav.mode, Mode::Normal);
    open_potion_menu(&mut app, PotionId::FruitJuice);
    let frame = app.frame_text(80, 24);
    assert!(frame.contains("Drink") && frame.contains("Discard"), "{frame}");
    render_all(&app, "potion menu on rewards");
    let max_hp = app.sim.g.creatures[0].max_hp;
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::UsePotion { slot: juice, target: Some(CreatureId::PLAYER) }));
    app.apply(a.unwrap());
    assert!(app.sim.g.creatures[0].max_hp > max_hp);
    // The same rewards screen is still open, the potion is gone.
    assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Rewards));
    assert!(app.sim.g.players[0].potions[juice as usize].is_none());
    assert!(app.ui.log.iter().any(|l| sts2_tui::fmt::plain_text(l).contains("You use Fruit Juice")));
    // Discard the other one through the menu's last row.
    open_potion_menu(&mut app, PotionId::BlockPotion);
    assert_eq!(app.ui.handle_key(&app.sim, Key::Up), None);
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::DiscardPotion { slot: block }));
    app.apply(a.unwrap());
    assert!(app.sim.g.players[0].potions[block as usize].is_none());
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('n')), Some(Action::Skip));
}

#[test]
fn potion_menu_in_a_shop() {
    sts2::init();
    let mut found = false;
    'seeds: for i in 0..40 {
        let mut app = run_at_map(&format!("POTSHOP{i}"), CharacterId::Silent);
        for _ in 0..4000 {
            if app.ui.screen.kind == ScreenKind::Choice(SK::Shop) {
                break;
            }
            if !app.agent_step() {
                continue 'seeds;
            }
        }
        if app.ui.screen.kind != ScreenKind::Choice(SK::Shop) {
            continue;
        }
        found = true;
        // Make room for the potions under test.
        for s in app.sim.g.players[0].potions.iter_mut().chain(app.sim.pending.as_mut().unwrap().base.players[0].potions.iter_mut()) {
            *s = None;
        }
        give_potion(&mut app, PotionId::FoulPotion);
        give_potion(&mut app, PotionId::FirePotion);
        assert!(app.ui.screen.region(RegionKind::Other).is_none(), "raw action buttons in the shop");
        let foul = slot_of(&app, PotionId::FoulPotion);
        let fire = slot_of(&app, PotionId::FirePotion);
        let frame = app.frame_text(120, 40);
        assert!(frame.contains("Your gold:") && frame.contains("Potions [") && frame.contains("Foul Potion"), "{frame}");
        render_all(&app, "shop with potions");
        // Fire Potion: combat only, so the menu has Discard alone.
        open_potion_menu(&mut app, PotionId::FirePotion);
        assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), Some(Action::DiscardPotion { slot: fire }));
        assert_eq!(app.ui.handle_key(&app.sim, Key::Esc), None);
        // The Foul Potion is thrown at the merchant for gold.
        open_potion_menu(&mut app, PotionId::FoulPotion);
        assert!(app.frame_text(120, 40).contains("Throw"));
        let gold = app.sim.g.players[0].gold;
        let a = app.ui.handle_key(&app.sim, Key::Char('1'));
        assert_eq!(a, Some(Action::UsePotion { slot: foul, target: None }));
        app.apply(a.unwrap());
        assert!(app.sim.g.players[0].gold > gold);
        assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Shop));
        let frame = app.frame_text(120, 40);
        assert!(frame.contains(&format!("Your gold: {}", app.sim.g.players[0].gold)), "{frame}");
        break;
    }
    assert!(found, "no run reached a shop");
}

#[test]
fn picks_of_a_multi_pick_can_be_taken_back() {
    // Purity: exhaust up to 3 cards from the hand.
    let deck = vec![(CardId::Purity, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)];
    let mut app = sandbox(CharacterId::Ironclad, "DESEL", Some(deck), vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let hand = app.sim.g.combat().pcs[0].hand.clone();
    let purity = hand.iter().position(|c| app.sim.g.card(*c).id == CardId::Purity).expect("Purity in hand") as u8;
    app.apply(Action::PlayCard { hand: purity, target: None });
    let (req, _) = app.sim.pending_choice().expect("Purity asks which cards to exhaust");
    assert!(req.min != req.max && req.max > 1, "{req:?}");
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('1')), Some(Action::Select { idx: 0 }));
    app.apply(Action::Select { idx: 0 });
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('2')), Some(Action::Select { idx: 1 }));
    app.apply(Action::Select { idx: 1 });
    assert_eq!(app.sim.pending_choice().unwrap().1, &[0, 1]);
    assert!(app.ui.legal.contains(&Action::Deselect { idx: 0 }) && app.ui.legal.contains(&Action::Deselect { idx: 1 }));
    assert!(app.ui.screen.region(RegionKind::Other).is_none(), "raw Deselect buttons");
    let (_, region) = app.ui.screen.region(RegionKind::Options).unwrap();
    assert!(region.entries[0].picked && region.entries[1].picked && !region.entries[2].picked);
    assert_eq!(region.entries[0].act, Act::Do(Action::Deselect { idx: 0 }));
    let frame = app.frame_text(120, 40);
    assert_eq!(frame.matches("[x]").count(), 2, "{frame}");
    assert!(frame.contains("Picked 2/"), "{frame}");
    render_all(&app, "multi-pick");
    // Toggling the first pick (focus it, enter) sends Deselect.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Home), None);
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::Deselect { idx: 0 }));
    app.apply(a.unwrap());
    assert_eq!(app.sim.pending_choice().unwrap().1, &[1]);
    let frame = app.frame_text(120, 40);
    assert_eq!(frame.matches("[x]").count(), 1, "{frame}");
    // The number key toggles too; then the pick can be made again and confirmed.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('2')), Some(Action::Deselect { idx: 1 }));
    app.apply(Action::Deselect { idx: 1 });
    assert!(app.sim.pending_choice().unwrap().1.is_empty());
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('1')), Some(Action::Select { idx: 0 }));
    app.apply(Action::Select { idx: 0 });
    let chosen = app.sim.pending_choice().unwrap().0.cards[0];
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('c')), Some(Action::Confirm));
    app.apply(Action::Confirm);
    assert_eq!(app.ui.screen.kind, ScreenKind::Combat);
    // Only the card that was still picked is exhausted (next to Purity itself).
    let exhaust = &app.sim.g.combat().pcs[0].exhaust;
    assert!(exhaust.contains(&chosen));
    assert_eq!(exhaust.iter().filter(|c| app.sim.g.card(**c).id != CardId::Purity).count(), 1);
}

#[test]
fn fake_merchant_screen() {
    let mut app = run_at_map("FAKEM", CharacterId::Regent);
    app.sim.g.players[0].gold = 120;
    give_potion(&mut app, PotionId::FoulPotion);
    app.sim.debug_enter_event(EventId::FakeMerchant);
    app.ui.sync(&mut app.sim);
    assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Shop));
    let (req, _) = app.sim.pending_choice().unwrap();
    assert_eq!(req.page.as_deref(), Some("FAKE_MERCHANT"));
    let items = req.items.clone();
    assert!(!items.is_empty());
    assert!(app.ui.screen.region(RegionKind::Other).is_none());
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("The Merchant???"), "{frame}");
    assert!(frame.contains("Welcome, fellow relic connoisseur!"), "{frame}");
    assert!(frame.contains("Your gold: 120"), "{frame}");
    assert!(frame.contains("[Leave (n)]"), "{frame}");
    let mut affordable = None;
    for (i, item) in items.iter().enumerate() {
        let ChoiceItem::ShopEntry { entry: sts2::core::run::shop::ShopEntryInfo::Relic(r), cost, affordable: ok } = item else { panic!("unexpected item {item:?}") };
        assert!(frame.contains(&sts2_tui::text::relic_name(*r)), "{r:?} missing in\n{frame}");
        assert!(frame.contains(&format!("{cost}g")), "{frame}");
        let (_, region) = app.ui.screen.region(RegionKind::Options).unwrap();
        assert_eq!(region.entries[i].act.is_none(), !ok);
        if *ok {
            affordable = Some((i, *r));
        }
    }
    render_all(&app, "fake merchant");
    // Buy something if the gold allows it.
    if let Some((i, relic)) = affordable {
        let a = app.ui.handle_key(&app.sim, Key::Char(char::from_digit(i as u32 + 1, 10).unwrap()));
        assert_eq!(a, Some(Action::Select { idx: i as u16 }));
        app.apply(a.unwrap());
        assert!(app.sim.g.players[0].relics.iter().any(|r| r.id == relic));
        assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Shop));
        assert!(app.ui.log.iter().any(|l| sts2_tui::fmt::plain_text(l).contains("Obtained")));
    }
    // An entry that costs too much explains itself instead of acting.
    if let Some(i) = app.sim.pending_choice().unwrap().0.items.iter().position(|it| matches!(it, ChoiceItem::ShopEntry { affordable: false, .. })) {
        assert_eq!(app.ui.handle_key(&app.sim, Key::Char(char::from_digit(i as u32 + 1, 10).unwrap())), None);
        assert!(app.ui.message.is_some());
    }
    // The Foul Potion is thrown from the belt: the merchant drops the act and fights.
    let foul = slot_of(&app, PotionId::FoulPotion);
    open_potion_menu(&mut app, PotionId::FoulPotion);
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Throw") && frame.contains("Discard"), "{frame}");
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::UsePotion { slot: foul, target: None }));
    app.apply(a.unwrap());
    assert_eq!(app.ui.screen.kind, ScreenKind::Combat);
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Enemies"), "{frame}");
    render_all(&app, "fake merchant fight");
}

fn sphere(app: &App) -> Option<Board> {
    app.sim.pending_choice().and_then(|(req, _)| sts2_tui::text::sphere_of(req)).cloned()
}

#[test]
fn crystal_sphere_is_played_on_a_board() {
    let mut app = run_at_map("SPHERE", CharacterId::Defect);
    app.sim.g.players[0].gold = 300;
    app.sim.debug_enter_event(EventId::CrystalSphere);
    app.ui.sync(&mut app.sim);
    let frame = app.frame_text(120, 40);
    assert!(frame.contains("Crystal Sphere") && frame.contains("Uncover Future") && frame.contains("Payment Plan"), "{frame}");
    // The curse's title is an event string var.
    assert!(frame.contains("Gain a Debt. Divine 6 times."), "{frame}");
    // Payment Plan: six divinations.
    let a = app.ui.handle_key(&app.sim, Key::Char('2'));
    assert_eq!(a, Some(Action::Select { idx: 1 }));
    app.apply(a.unwrap());
    let s = sphere(&app).expect("the minigame");
    assert_eq!((s.divinations_left, s.tool, s.height, s.width), (6, BoardTool::Big, 11, 11));
    let (ri, grid) = app.ui.screen.region(RegionKind::Grid).expect("a board region");
    assert_eq!((ri, grid.cols, grid.entries.len()), (0, 11, 121));
    assert!(app.ui.screen.region(RegionKind::Options).is_none() && app.ui.screen.region(RegionKind::Other).is_none());
    // The cursor starts in the middle of the board.
    assert_eq!(app.ui.nav.entry(&app.ui.screen).map(|e| e.thing.clone()), Some(Thing::Cell { x: 5, y: 5 }));
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        assert!(frame.contains("6 Divinations remain"), "{w}x{h}:\n{frame}");
        assert!(frame.contains("Big Divination"), "{w}x{h}:\n{frame}");
        assert!(frame.contains("▒"), "{w}x{h}: no fog\n{frame}");
        assert!(!frame.contains("CELL") && !frame.contains("minigame"), "{w}x{h}: raw option text\n{frame}");
    }
    render_all(&app, "crystal sphere");
    // The four corners start uncovered: cursor keys stop at the edges, enter on a clear cell does nothing.
    for _ in 0..20 {
        assert_eq!(app.ui.handle_key(&app.sim, Key::Left), None);
        assert_eq!(app.ui.handle_key(&app.sim, Key::Up), None);
    }
    assert_eq!(app.ui.nav.entry(&app.ui.screen).map(|e| e.thing.clone()), Some(Thing::Cell { x: 0, y: 0 }));
    assert_eq!(s.cell(0, 0), Some(BoardCell::Empty));
    assert_eq!(app.ui.handle_key(&app.sim, Key::Enter), None);
    assert_eq!(app.ui.message.as_deref(), Some("Already uncovered."));
    // `t` switches to the small tool and back; number keys do not pick cells.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Char('1')), None);
    let a = app.ui.handle_key(&app.sim, Key::Char('t'));
    assert_eq!(a, Some(Action::Select { idx: 0 }));
    app.apply(a.unwrap());
    let s2 = sphere(&app).unwrap();
    assert!(s2.tool == BoardTool::Small && s2.divinations_left == 6 && s2.cells == s.cells);
    assert!(app.frame_text(120, 40).contains("Small Divination"));
    // The cursor stays where it was across decisions.
    assert_eq!(app.ui.nav.entry(&app.ui.screen).map(|e| e.thing.clone()), Some(Thing::Cell { x: 0, y: 0 }));
    // Small tool: walk to (5,5) and uncover exactly that cell.
    for _ in 0..5 {
        app.ui.handle_key(&app.sim, Key::Right);
        app.ui.handle_key(&app.sim, Key::Char('j'));
    }
    assert_eq!(app.ui.nav.entry(&app.ui.screen).map(|e| e.thing.clone()), Some(Thing::Cell { x: 5, y: 5 }));
    let fog = |s: &Board| s.cells.iter().filter(|c| **c == BoardCell::Hidden).count();
    let a = app.ui.handle_key(&app.sim, Key::Enter).expect("a fogged cell is divined with enter");
    let (req, _) = app.sim.pending_choice().unwrap();
    assert_eq!(req.items[match a {
        Action::Select { idx } => idx as usize,
        other => panic!("{other:?}"),
    }], ChoiceItem::Cell { x: 5, y: 5 });
    app.apply(a);
    let s3 = sphere(&app).unwrap();
    assert_eq!((s3.divinations_left, fog(&s3)), (5, fog(&s2) - 1));
    assert_ne!(s3.cell(5, 5), Some(BoardCell::Hidden));
    // Back to the big tool through the button row (tab, enter), then spend the rest.
    assert_eq!(app.ui.handle_key(&app.sim, Key::Tab), None);
    let a = app.ui.handle_key(&app.sim, Key::Enter);
    assert_eq!(a, Some(Action::Select { idx: 0 }));
    app.apply(a.unwrap());
    assert_eq!(sphere(&app).unwrap().tool, BoardTool::Big);
    assert_eq!(app.ui.handle_key(&app.sim, Key::BackTab), None);
    let targets = [(2u8, 5u8), (8, 5), (5, 2), (5, 8), (8, 8)];
    for (n, (x, y)) in targets.into_iter().enumerate() {
        let before = sphere(&app).expect("still divining");
        assert_eq!(before.divinations_left, 5 - n as i32);
        // Move the cursor to (x, y).
        for _ in 0..11 {
            app.ui.handle_key(&app.sim, Key::Left);
            app.ui.handle_key(&app.sim, Key::Up);
        }
        for _ in 0..x {
            app.ui.handle_key(&app.sim, Key::Right);
        }
        for _ in 0..y {
            app.ui.handle_key(&app.sim, Key::Down);
        }
        assert_eq!(app.ui.nav.entry(&app.ui.screen).map(|e| e.thing.clone()), Some(Thing::Cell { x, y }));
        render_all(&app, "crystal sphere move");
        let Some(a) = app.ui.handle_key(&app.sim, Key::Enter) else {
            // Already uncovered by an earlier 3x3: any fogged cell will do.
            let a = app.ui.legal.iter().copied().rfind(|a| matches!(a, Action::Select { idx } if *idx > 0)).unwrap();
            app.apply(a);
            continue;
        };
        app.apply(a);
        if let Some(after) = sphere(&app) {
            // The big tool clears the whole 3x3 around the cursor.
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    assert_ne!(after.cell((x as i32 + dx) as usize, (y as i32 + dy) as usize), Some(BoardCell::Hidden));
                }
            }
            assert!(fog(&after) < fog(&before));
        }
    }
    // The last divination ends the minigame: what was uncovered is offered as rewards.
    assert!(sphere(&app).is_none());
    assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Rewards));
    render_all(&app, "crystal sphere rewards");
}

/// Walks every event with random choices (events that start fights are left there), rendering
/// each page; returns the pages that had a locked option.
#[test]
fn every_event_renders_with_its_text_and_locked_options_are_inert() {
    let base = run_at_map("EVENTS", CharacterId::Necrobinder);
    let mut rng = Rng::new(7);
    let mut locked_seen = 0;
    let mut unresolved: BTreeSet<String> = BTreeSet::new();
    let mut untitled: BTreeSet<String> = BTreeSet::new();
    for &id in EventId::ALL.iter() {
        for round in 0..6 {
            let mut app = App::new(base.sim.clone(), "unused.save".into());
            app.sim.g.players[0].gold = 150 * round;
            if round % 2 == 1 {
                for p in [PotionId::FirePotion, PotionId::BlockPotion] {
                    sts2::core::api::add_potion_silently(&mut app.sim.g, PlayerId::P0, p);
                }
            }
            let entered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut sim = app.sim.clone();
                sim.debug_enter_event(id);
                sim
            }));
            // Some events cannot be entered out of context (they assert on the run's state).
            let Ok(sim) = entered else { continue };
            app.sim = sim;
            app.ui.sync(&mut app.sim);
            for step in 0..60 {
                let ScreenKind::Choice(kind) = app.ui.screen.kind else { break };
                let what = format!("event {id:?} round {round} step {step}");
                let (_, missing) = sts2_tui::fmt::unresolved_in(|| render_all(&app, &what));
                for m in missing {
                    unresolved.insert(format!("{id:?}:{m}"));
                }
                assert!(app.ui.screen.region(RegionKind::Other).is_none(), "{what}: raw action buttons");
                if kind == SK::Event {
                    let (req, _) = app.sim.pending_choice().unwrap();
                    let frame = app.frame_text(200, 60);
                    for (i, item) in req.items.iter().enumerate() {
                        let ChoiceItem::EventOption { key, locked, relic, text: own } = item else { panic!("{what}: {item:?}") };
                        let (title, _) = sts2_tui::text::event_option(&app.sim.g, key, *relic, own);
                        assert!(frame.contains(title.trim()), "{what}: option {key} ({title}) is not on screen\n{frame}");
                        if sts2_tui::loc::get("events", &format!("{key}.title")).or(sts2_tui::loc::get("ancients", &format!("{key}.title"))).is_none() && relic.is_none() && !key.contains(".dialogue.") {
                            untitled.insert(key.clone());
                        }
                        if *locked {
                            locked_seen += 1;
                            assert!(frame.contains("(locked)"), "{what}: {frame}");
                            assert!(!app.ui.legal.contains(&Action::Select { idx: i as u16 }));
                            let (_, region) = app.ui.screen.region(RegionKind::Options).unwrap();
                            assert!(region.entries[i].act.is_none());
                            // Enter on it explains, and does not act.
                            let mut probe = App::new(app.sim.clone(), "unused.save".into());
                            if i < 10 {
                                assert_eq!(probe.ui.handle_key(&probe.sim, Key::Char(char::from_digit((i as u32 + 1) % 10, 10).unwrap())), None);
                                assert_eq!(probe.ui.message.as_deref(), Some("This option is locked."));
                                assert!(probe.ui.nav.popups.is_empty());
                            }
                        }
                    }
                }
                if app.ui.legal.is_empty() {
                    break;
                }
                // Prefer answering the screen over fiddling with potions.
                let picks: Vec<Action> = app.ui.legal.iter().copied().filter(|a| !matches!(a, Action::UsePotion { .. } | Action::DiscardPotion { .. })).collect();
                let pool = if picks.is_empty() { app.ui.legal.clone() } else { picks };
                let a = pool[rng.next_int(pool.len() as i32) as usize];
                app.apply(a);
                if app.sim.g.run().event.is_none() {
                    break;
                }
            }
        }
    }
    eprintln!("locked options seen: {locked_seen}; unresolved text variables: {unresolved:?}; options without a title entry: {untitled:?}");
    assert!(locked_seen > 0, "no event page with a locked option was reached");
    assert!(unresolved.is_empty(), "event text with unfilled variables: {unresolved:?}");
}

#[test]
fn visited_unknown_points_show_what_they_were() {
    use sts2::core::map::MapPointType;
    use sts2::core::view;
    sts2::init();
    let mut shown = BTreeSet::new();
    for i in 0..12 {
        let mut app = run_at_map(&format!("UNKNOWN{i}"), CharacterId::Ironclad);
        for _ in 0..1500 {
            if !app.agent_step() {
                break;
            }
            if app.ui.screen.kind != ScreenKind::Map {
                continue;
            }
            let g = &app.sim.g;
            let run = g.run();
            let map = run.map.as_ref().unwrap();
            for &c in &run.visited {
                let ty = map.p(map.get_point(c.col, c.row).unwrap()).ty;
                let room = view::visited_room_type(g, c).expect("a visited point has a history entry");
                let (glyph, _) = sts2_tui::text::map_point_glyph(g, c, ty);
                if ty != MapPointType::Unknown {
                    assert_eq!(glyph, sts2_tui::text::point_glyph(ty).0);
                    continue;
                }
                let want = match room {
                    RoomType::Monster => 'M',
                    RoomType::Elite => 'E',
                    RoomType::Treasure => 'T',
                    RoomType::Shop => '$',
                    RoomType::Event => '?',
                    other => panic!("an Unknown point became {other:?}"),
                };
                assert_eq!(glyph, want, "{c:?} was {room:?}");
                if want != '?' && shown.insert(want) {
                    // The map box (left of the 34-column legend, below the title row) draws exactly
                    // one glyph per point: count them.
                    let frame = app.frame_text(200, 60);
                    let drawn: usize = frame.lines().skip(2).map(|l| l.chars().take(200 - 34).filter(|ch| *ch == want).count()).sum();
                    let on_map = |p: &&sts2::core::map::MapPoint| map.get_point(p.coord.col, p.coord.row).is_some_and(|i| map.p(i) == *p);
                    let expected = map.points.iter().filter(on_map).filter(|p| sts2_tui::text::map_point_glyph(g, p.coord, p.ty).0 == want).count();
                    let unrevealed = map.points.iter().filter(on_map).filter(|p| sts2_tui::text::point_glyph(p.ty).0 == want).count();
                    assert!(expected > unrevealed);
                    assert_eq!(drawn, expected, "{want}: {frame}");
                    render_all(&app, "map with a revealed unknown point");
                }
            }
            // An unvisited Unknown point keeps its question mark.
            if let Some(p) = map.points.iter().find(|p| p.ty == MapPointType::Unknown && !run.visited.contains(&p.coord)) {
                assert_eq!(sts2_tui::text::map_point_glyph(g, p.coord, p.ty).0, '?');
            }
        }
        if shown.len() >= 2 {
            break;
        }
    }
    assert!(!shown.is_empty(), "no Unknown point turned out to be a fight, shop or treasure");
}

#[test]
fn game_over_screen_sums_up_the_run() {
    sts2::init();
    let mut app = App::new(Sim::new_run("SUMMARY", CharacterId::Silent, 4), "unused.save".into());
    let mut n = 0;
    while app.agent_step() {
        n += 1;
        assert!(n < 200_000);
    }
    assert!(matches!(app.sim.context(), Context::RunOver { victory: false }));
    let g = &app.sim.g;
    let sum = sts2::core::view::run_summary(g);
    assert_eq!(sum.floors, g.total_floor);
    assert_eq!(sum.act, g.act_index + 1);
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        for want in [
            format!("Floors Climbed: {}", g.total_floor),
            format!("Act {}", g.act_index + 1),
            format!("Bosses Slain: {}", sum.bosses_slain),
            format!("Elites Killed: {}", sum.elites_slain),
            "Ascension: 4".to_string(),
            format!("Gold: {}", g.players[0].gold),
            format!("Deck: {} cards", g.players[0].deck.len()),
            format!("Relics: {}", g.players[0].relics.len()),
            format!("Seed: {}", g.seed_string),
        ] {
            assert!(frame.contains(&want), "{w}x{h}: missing {want:?}\n{frame}");
        }
    }
    // A boss the player died to is not counted as slain.
    let mut deep = run_at_map("SUMMARY2", CharacterId::Ironclad);
    let mut n = 0;
    while deep.sim.g.act_index == 0 && deep.agent_step() {
        n += 1;
        assert!(n < 100_000, "act 1 does not end");
    }
    if deep.sim.g.act_index >= 1 {
        let sum = sts2::core::view::run_summary(&deep.sim.g);
        assert_eq!(sum.bosses_slain, 1, "{sum:?}");
        assert_eq!(sum.bosses.len(), 1);
    }
}

#[test]
fn the_log_names_creatures_that_are_gone() {
    // A lethal hit: the monster is dead (and the sandbox combat over) when the events are read.
    let deck = vec![(CardId::StrikeIronclad, 0); 5];
    let mut app = sandbox(CharacterId::Ironclad, "LOGNAME", Some(deck), vec![], SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let enemy = app.sim.g.combat().enemies[0];
    let name = sts2_tui::text::creature_name(&app.sim.g, enemy);
    app.sim.with_cx(|cx| {
        sts2::core::cmd::creature::set_current_hp_internal(cx.g, enemy, sts2::core::dotnet::Dec::from_i32(1));
        Ok(())
    });
    app.ui.sync(&mut app.sim);
    let a = app.ui.legal.iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(t), .. } if *t == enemy)).unwrap();
    app.apply(a);
    app.sim.end_combat();
    let lines: Vec<String> = app.ui.log.iter().map(|l| sts2_tui::fmt::plain_text(l)).collect();
    assert!(lines.iter().any(|l| *l == format!("You play Strike on {name}")), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with(&format!("{name} takes")) && l.ends_with("and dies")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains('?')), "{lines:?}");
    // Orbs are logged for the Defect.
    let mut app = sandbox(CharacterId::Defect, "LOGORB", Some(vec![(CardId::Zap, 0); 5]), vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let a = app.ui.legal.iter().copied().find(|a| matches!(a, Action::PlayCard { .. })).unwrap();
    app.apply(a);
    assert!(app.ui.log.iter().any(|l| sts2_tui::fmt::plain_text(l) == "You channel Lightning"), "{:?}", app.ui.log);
}

#[test]
fn model_specific_description_variables_are_filled() {
    use sts2_tui::fmt::plain_text;
    use sts2_tui::text;
    sts2::init();
    // Mad Science: type and rider come from the card instance.
    let mut spec = SandboxSpec::new("VARS", CharacterId::Ironclad);
    spec.deck = Some(vec![(CardId::MadScience, 0)]);
    let mut sim = Sim::sandbox(&spec);
    let uid = sim.g.players[0].deck[0];
    sim.g.card_mut(uid).state[0] = CardType::Attack as i32;
    sim.g.card_mut(uid).state[1] = 5; // Wisdom
    let desc = plain_text(&text::card_desc(&sim.g, uid, None));
    assert!(desc.starts_with("Deal ") && desc.contains("damage.") && desc.contains("Draw ") && !desc.contains('?'), "{desc}");
    sim.g.card_mut(uid).state[1] = 2; // Violence
    let desc = plain_text(&text::card_desc(&sim.g, uid, None));
    assert!(desc.contains(" times."), "{desc}");
    // Relics: enchantment names and per-instance values.
    let g = &sim.g;
    assert!(plain_text(&text::relic_desc(g, RelicId::RoyalStamp)).contains(&text::enchantment_name(EnchantmentId::RoyallyApproved)));
    assert!(plain_text(&text::relic_desc(g, RelicId::PaelsClaw)).contains(&text::enchantment_name(EnchantmentId::Goopy)));
    assert!(plain_text(&text::relic_desc(g, RelicId::PaelsGrowth)).contains(&text::enchantment_name(EnchantmentId::Clone)));
    assert!(plain_text(&text::relic_desc(g, RelicId::SeaGlass)).contains("another character"));
    assert!(plain_text(&text::relic_desc(g, RelicId::DustyTome)).contains("an Ancient Card"));
    let mut spec = SandboxSpec::new("VARS", CharacterId::Ironclad);
    spec.relics = Some(vec![RelicId::SeaGlass, RelicId::DustyTome, RelicId::TouchOfOrobas]);
    let mut sim = Sim::sandbox(&spec);
    sim.g.players[0].relics[0].state[0] = CharacterId::Silent as i32 + 1;
    sim.g.players[0].relics[1].state[0] = CardId::Apotheosis as i32 + 1;
    sim.g.players[0].relics[2].state[0] = RelicId::BurningBlood as i32 + 1;
    sim.g.players[0].relics[2].state[1] = RelicId::BlackBlood as i32 + 1;
    let g = &sim.g;
    assert!(plain_text(&text::relic_desc(g, RelicId::SeaGlass)).contains("cards from The Silent"), "{}", plain_text(&text::relic_desc(g, RelicId::SeaGlass)));
    assert!(plain_text(&text::relic_desc(g, RelicId::DustyTome)).contains("obtain Apotheosis"));
    let orobas = plain_text(&text::relic_desc(g, RelicId::TouchOfOrobas));
    assert!(orobas.contains("replace Burning Blood with Black Blood"), "{orobas}");
    // No relic or potion prints a number where a name belongs.
    for &id in RelicId::ALL.iter() {
        let d = plain_text(&text::relic_desc(g, id));
        let tpl = sts2_tui::loc::raw("relics", &format!("{}.description", id.slug()));
        assert!(!d.contains("with 0.") && (!d.contains('?') || tpl.contains('?')), "{id:?}: {d}");
    }
}

fn event_app(seed: &str, ch: CharacterId, potions: &[PotionId], id: EventId) -> App {
    let mut app = run_at_map(seed, ch);
    for p in potions {
        assert!(sts2::core::api::add_potion_silently(&mut app.sim.g, PlayerId::P0, *p));
    }
    app.sim.debug_enter_event(id);
    app.ui.sync(&mut app.sim);
    app
}

fn option_texts(app: &App) -> Vec<(String, String)> {
    let (req, _) = app.sim.pending_choice().expect("a pending choice");
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, relic, text: own, .. } => {
                let (title, desc) = sts2_tui::text::event_option(&app.sim.g, key, *relic, own);
                (title, sts2_tui::fmt::plain_text(&desc))
            }
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn event_options_show_their_own_variables() {
    // The Future of Potions: one option per potion, each with its own rarity, potion and card type.
    let app = event_app("OPTVARS", CharacterId::Ironclad, &[PotionId::FairyInABottle, PotionId::FirePotion, PotionId::CureAll], EventId::TheFutureOfPotions);
    let opts = option_texts(&app);
    assert_eq!(opts.iter().map(|o| o.0.as_str()).collect::<Vec<_>>(), ["Insert Rare Potion", "Insert Common Potion", "Insert Uncommon Potion"]);
    for ((_, desc), (potion, rarity)) in opts.iter().zip([("Fairy in a Bottle", "Rare"), ("Fire Potion", "Common"), ("Cure All", "Uncommon")]) {
        let head = format!("Lose {potion}. Obtain an Upgraded {rarity} ");
        assert!(desc.starts_with(&head), "{desc}");
        let ty = desc[head.len()..].trim_end_matches('.');
        assert!(["Attack", "Skill", "Power"].contains(&ty), "{desc}");
    }
    for (w, h) in SIZES {
        let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
        assert!(missing.is_empty(), "{w}x{h}: unfilled variables {missing:?}");
        for (title, _) in &opts {
            assert!(frame.contains(title.as_str()), "{w}x{h}: {title} is not on screen\n{frame}");
        }
        assert!(!frame.contains("Insert ? Potion") && !frame.contains("Insert  Potion"), "{w}x{h}:\n{frame}");
    }
    // The focused option's description is in the detail pane where there is room for one.
    let frame = app.frame_text(200, 60);
    assert!(frame.contains("Lose Fairy in a Bottle."), "{frame}");
    render_all(&app, "future of potions");

    // The Doll Room: each doll's option names its relic.
    let mut app = event_app("OPTVARS2", CharacterId::Silent, &[], EventId::DollRoom);
    app.apply(Action::Select { idx: 2 });
    let opts = option_texts(&app);
    assert_eq!(opts.len(), 3);
    for (title, desc) in &opts {
        assert_eq!(*desc, format!("Receive {title}."));
    }
    for (w, h) in SIZES {
        let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
        assert!(missing.is_empty(), "{w}x{h}: unfilled variables {missing:?}");
        for (title, _) in &opts {
            assert!(frame.contains(title.as_str()), "{w}x{h}: {title} is not on screen\n{frame}");
        }
    }
    render_all(&app, "doll room");
}

#[test]
fn ancients_offer_configured_relics_with_their_text() {
    // Orobas' Sea Glass shows whose cards it holds; Darv's Dusty Tome names its card.
    let mut seen = (false, false);
    for i in 0..40 {
        for (ev, relic) in [(EventId::Orobas, RelicId::SeaGlass), (EventId::Darv, RelicId::DustyTome)] {
            let base = run_at_map(&format!("ANCIENT{i}"), CharacterId::Ironclad);
            let entered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut sim = base.sim.clone();
                sim.debug_enter_event(ev);
                sim
            }));
            let Ok(sim) = entered else { continue };
            let mut app = App::new(sim, "unused.save".into());
            app.ui.sync(&mut app.sim);
            let Some((req, _)) = app.sim.pending_choice() else { continue };
            let Some(idx) = req.items.iter().position(|it| matches!(it, ChoiceItem::EventOption { relic: Some(r), text: own, .. } if *r == relic && own.relic_state.is_some())) else { continue };
            let (_, desc) = &option_texts(&app)[idx];
            if relic == RelicId::SeaGlass {
                assert!(desc.contains("cards from The ") && !desc.contains("another character"), "{desc}");
                seen.0 = true;
            } else {
                assert!(desc.starts_with("Obtain ") && desc.ends_with("+.") && !desc.contains("an Ancient Card"), "{desc}");
                seen.1 = true;
            }
            // Focus the option: its detail pane uses the same instance.
            for _ in 0..idx {
                app.ui.handle_key(&app.sim, Key::Down);
            }
            for (w, h) in SIZES {
                let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
                assert!(missing.is_empty(), "{w}x{h}: {missing:?}");
                assert!(!frame.contains("another character") && !frame.contains("an Ancient Card"), "{w}x{h}:\n{frame}");
            }
            render_all(&app, "ancient offer");
        }
        if seen == (true, true) {
            break;
        }
    }
    assert_eq!(seen, (true, true), "no ancient offered a configured Sea Glass / Dusty Tome");
}

#[test]
fn a_finished_event_says_its_last_words_on_the_map() {
    let mut app = event_app("CLOSING", CharacterId::Ironclad, &[], EventId::DollRoom);
    // Nothing of the kind while the event is open.
    assert!(sts2_tui::text::event_closing(&app.sim.g).is_none());
    app.apply(Action::Select { idx: 0 }); // a random doll; the event is over
    assert_eq!(app.ui.screen.kind, ScreenKind::Map);
    let legal_before = app.ui.legal.clone();
    let (title, segs) = sts2_tui::text::event_closing(&app.sim.g).expect("closing text");
    let body = sts2_tui::fmt::plain_text(&segs);
    assert_eq!(title, sts2_tui::text::event_title(EventId::DollRoom));
    assert!(body.len() > 20 && !body.contains('{') && !body.contains('['), "{body}");
    let needle: String = body.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        assert!(frame.contains(&title), "{w}x{h}: no title\n{frame}");
        assert!(frame.contains(&needle), "{w}x{h}: no closing text ({needle})\n{frame}");
        // The map is still there below it.
        assert!(frame.contains("Legend") || w < 70, "{w}x{h}:\n{frame}");
    }
    render_all(&app, "closing page on the map");
    // It is display only: the same actions, reachable through the same keys.
    assert_eq!(app.sim.legal_actions().to_vec(), legal_before);
    let found = reachable(&app.sim, &app.ui.screen, &app.ui.nav);
    assert_eq!(found.len(), legal_before.len());
    // The log has the full text, once.
    let lines: Vec<String> = app.ui.log.iter().map(|l| sts2_tui::fmt::plain_text(l)).collect();
    let logged: Vec<&String> = lines.iter().filter(|l| l.starts_with(&format!("{title}: "))).collect();
    assert_eq!(logged.len(), 1, "{lines:?}");
    assert!(logged[0].ends_with(body.split('\n').last().unwrap().trim()), "{logged:?}");
    app.ui.sync(&mut app.sim);
    assert_eq!(app.ui.log.iter().filter(|l| sts2_tui::fmt::plain_text(l).starts_with(&format!("{title}: "))).count(), 1);
    // Neow has no page text: nothing is shown for her.
    let neow = run_at_map("CLOSING2", CharacterId::Silent);
    assert!(sts2::core::run::event::closing_page(&neow.sim.g).is_some());
    assert!(sts2_tui::text::event_closing(&neow.sim.g).is_none());
    // Travelling on drops it.
    let travel = app.ui.legal.iter().copied().find(|a| matches!(a, Action::Travel { .. })).unwrap();
    app.apply(travel);
    assert!(sts2_tui::text::event_closing(&app.sim.g).is_none());
    render_all(&app, "after the closing page");
}

#[test]
fn every_event_closing_page_renders() {
    // Random walks through every event; whenever one finishes back on the map its closing text
    // must be free of markup and unfilled variables.
    let base = run_at_map("CLOSINGS", CharacterId::Regent);
    let mut rng = Rng::new(3);
    let mut shown: BTreeSet<String> = BTreeSet::new();
    let mut unresolved: BTreeSet<String> = BTreeSet::new();
    for &id in EventId::ALL.iter() {
        for round in 0..4 {
            let mut app = App::new(base.sim.clone(), "unused.save".into());
            app.sim.g.players[0].gold = 200 * round;
            for p in [PotionId::FirePotion, PotionId::BlockPotion] {
                sts2::core::api::add_potion_silently(&mut app.sim.g, PlayerId::P0, p);
            }
            let entered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut sim = app.sim.clone();
                sim.debug_enter_event(id);
                sim
            }));
            let Ok(sim) = entered else { continue };
            app.sim = sim;
            app.ui.sync(&mut app.sim);
            for _ in 0..80 {
                if app.ui.screen.kind == ScreenKind::Map || app.ui.legal.is_empty() {
                    break;
                }
                if app.sim.g.combat.as_deref().is_some_and(|c| c.in_progress) {
                    break;
                }
                let picks: Vec<Action> = app.ui.legal.iter().copied().filter(|a| !matches!(a, Action::UsePotion { .. } | Action::DiscardPotion { .. })).collect();
                let pool = if picks.is_empty() { app.ui.legal.clone() } else { picks };
                app.apply(pool[rng.next_int(pool.len() as i32) as usize]);
            }
            if app.ui.screen.kind != ScreenKind::Map {
                continue;
            }
            let Some((ev, key)) = sts2::core::run::event::closing_page(&app.sim.g).map(|(e, k)| (e, k.to_string())) else { continue };
            assert_eq!(ev, id);
            let (closing, missing) = sts2_tui::fmt::unresolved_in(|| sts2_tui::text::event_closing(&app.sim.g));
            for m in missing {
                unresolved.insert(format!("{key}:{m}"));
            }
            if let Some((_, segs)) = closing {
                let body = sts2_tui::fmt::plain_text(&segs);
                assert!(!sts2_tui::fmt::has_markup(&body) && !body.contains('{') && !body.contains('}'), "{key}: {body}");
                shown.insert(key.clone());
                render_all(&app, &format!("closing page {key}"));
            }
        }
    }
    eprintln!("closing pages shown: {}; unresolved: {unresolved:?}", shown.len());
    assert!(shown.len() >= 40, "only {} closing pages were reached", shown.len());
    assert!(unresolved.is_empty(), "closing text with unfilled variables: {unresolved:?}");
}

#[test]
fn the_log_names_a_monsters_move_after_it_is_gone() {
    let mut app = sandbox(CharacterId::Ironclad, "LOGMOVE", None, vec![], SandboxCombat::Monsters(vec![MonsterId::SingleAttackMoveMonster]));
    let enemy = app.sim.g.combat().enemies[0];
    let move_id = sts2::core::view::monster_move_id(&app.sim.g, enemy).expect("a next move");
    let want = format!("{} uses {}", sts2_tui::text::monster_name(MonsterId::SingleAttackMoveMonster), sts2_tui::text::move_name(MonsterId::SingleAttackMoveMonster, move_id));
    // The monster moves, dies and the combat is torn down before the UI reads the events.
    app.sim.step(Action::EndTurn);
    app.sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, enemy, true));
    app.sim.end_combat();
    app.ui.sync(&mut app.sim);
    let lines: Vec<String> = app.ui.log.iter().map(|l| sts2_tui::fmt::plain_text(l)).collect();
    assert!(lines.contains(&want), "{want:?} not in {lines:?}");
    assert!(!lines.iter().any(|l| l.ends_with(" acts") || l.contains('?')), "{lines:?}");
    for (w, h) in SIZES {
        // The log popup shows it.
        let mut probe = App::new(app.sim.clone(), "unused.save".into());
        probe.ui.log = app.ui.log.clone();
        probe.ui.handle_key(&probe.sim, Key::Char('o'));
        let frame = probe.frame_text(w, h);
        assert!(frame.contains(&want), "{w}x{h}: {want}\n{frame}");
    }
    // Max HP changes and created cards are logged too.
    let mut app = sandbox(CharacterId::Ironclad, "LOGMISC", None, vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    app.sim.with_cx(|cx| sts2::core::cmd::creature::gain_max_hp(cx, CreatureId::PLAYER, sts2::core::dotnet::Dec::from_i32(7)));
    app.sim.with_cx(|cx| sts2::core::cmd::creature::lose_max_hp(cx, CreatureId::PLAYER, sts2::core::dotnet::Dec::from_i32(3), false));
    app.sim.with_cx(|cx| {
        sts2::core::cmd::card_pile::add_to_combat_and_preview(cx, PlayerId::P0, CardId::Dazed, PileType::Draw, 1, true, sts2::core::types::CardPilePosition::Bottom)?;
        Ok(())
    });
    app.ui.sync(&mut app.sim);
    let lines: Vec<String> = app.ui.log.iter().map(|l| sts2_tui::fmt::plain_text(l)).collect();
    for want in ["Max HP +7", "Max HP -3", "Dazed added to Draw Pile"] {
        assert!(lines.iter().any(|l| l == want), "{want:?} not in {lines:?}");
    }
}

#[test]
fn rest_site_options_use_the_engine_numbers() {
    use sts2::core::run::rest::{self, RestOption};
    use sts2_tui::fmt::plain_text;
    let mut app = run_at_map("RESTNUM", CharacterId::Ironclad);
    for r in [RelicId::Girya, RelicId::PumpkinCandle] {
        sts2::core::api::add_relic_silently(&mut app.sim.g, PlayerId::P0, r);
    }
    let g = &app.sim.g;
    let desc = |o| plain_text(&sts2_tui::text::rest_option(g, o).1);
    assert_eq!(desc(RestOption::Cook), format!("Remove {} cards from your Deck and gain {} Max HP.", rest::COOK_CARDS_TO_REMOVE, rest::COOK_MAX_HP_GAIN));
    assert_eq!(desc(RestOption::Kindle), format!("Add {} charges to Pumpkin Candle.", rest::KINDLE_AMOUNT));
    assert_eq!(desc(RestOption::Lift), format!("Start battles with +1 Strength. ({} Left)", rest::MAX_LIFTS));
    let _ = desc(RestOption::Heal);
    {
        // 30% of the Ironclad's 80 Max HP.
        let plain = Sim::sandbox(&SandboxSpec::new("RESTNUM", CharacterId::Ironclad));
        assert!(plain_text(&sts2_tui::text::rest_option(&plain.g, RestOption::Heal).1).contains("24"));
    }
    // On a real rest site, at every size.
    assert!(advance_until(&mut app, |a| a.ui.screen.kind == ScreenKind::Choice(SK::RestSite)), "no rest site reached");
    let (req, _) = app.sim.pending_choice().unwrap();
    assert!(req.items.contains(&ChoiceItem::RestOption(RestOption::Lift)) && req.items.contains(&ChoiceItem::RestOption(RestOption::Kindle)));
    let lifts = rest::option_text_vars(&app.sim.g, PlayerId::P0, RestOption::Lift)[0].1;
    for (w, h) in SIZES {
        let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
        assert!(missing.is_empty(), "{w}x{h}: {missing:?}");
        assert!(frame.contains("Train") && frame.contains("Kindle"), "{w}x{h}:\n{frame}");
        if w >= 120 {
            assert!(frame.contains(&format!("({lifts} Left)")), "{w}x{h}:\n{frame}");
            assert!(frame.contains(&format!("Add {} charges", rest::KINDLE_AMOUNT)), "{w}x{h}:\n{frame}");
        }
    }
    render_all(&app, "rest site with Girya and Pumpkin Candle");
}

#[test]
fn relic_descriptions_show_the_instance_values() {
    use sts2_tui::fmt::plain_text;
    use sts2_tui::text;
    sts2::init();
    let mut spec = SandboxSpec::new("RELVARS", CharacterId::Ironclad);
    spec.relics = Some(vec![RelicId::WongosMysteryTicket, RelicId::WingedBoots, RelicId::EmberTea, RelicId::BoneTea]);
    let mut sim = Sim::sandbox(&spec);
    let d = |sim: &Sim, id| plain_text(&text::relic_desc(&sim.g, id));
    assert!(d(&sim, RelicId::WongosMysteryTicket).ends_with("after 5 combats."), "{}", d(&sim, RelicId::WongosMysteryTicket));
    assert!(d(&sim, RelicId::EmberTea).starts_with("At the start of the next 5 combats,"));
    assert!(d(&sim, RelicId::BoneTea).starts_with("At the start of the next combat,"));
    sim.g.players[0].relics[0].state[0] = 4;
    sim.g.players[0].relics[1].state[0] = 1;
    sim.g.players[0].relics[2].state[0] = 3;
    assert!(d(&sim, RelicId::WongosMysteryTicket).ends_with("after 1 combat."), "{}", d(&sim, RelicId::WongosMysteryTicket));
    assert!(d(&sim, RelicId::WingedBoots).ends_with("travel to 2 times."), "{}", d(&sim, RelicId::WingedBoots));
    assert!(d(&sim, RelicId::EmberTea).starts_with("At the start of the next 2 combats,"), "{}", d(&sim, RelicId::EmberTea));
    // Archaic Tooth names the cards: on offer from the deck's starter card, held from the ancient one.
    assert_eq!(d(&sim, RelicId::ArchaicTooth), "Upon pickup, Transform Bash into Break.");
    let mut spec = SandboxSpec::new("RELVARS", CharacterId::Defect);
    spec.relics = Some(vec![RelicId::ArchaicTooth]);
    spec.deck = Some(vec![(CardId::Quadcast, 0)]);
    let held = Sim::sandbox(&spec);
    assert_eq!(d(&held, RelicId::ArchaicTooth), "Upon pickup, Transform Dualcast into Quadcast.");
    // The relic inspector shows them at every size.
    let mut app = App::new(sim, "unused.save".into());
    app.ui.handle_key(&app.sim, Key::Char('r'));
    for (w, h) in SIZES {
        let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
        assert!(missing.is_empty(), "{w}x{h}: {missing:?}");
        assert!(frame.contains("Wongo's Mystery Ticket"), "{w}x{h}:\n{frame}");
        if w >= 120 {
            assert!(frame.contains("after 1 combat."), "{w}x{h}:\n{frame}");
        }
    }
}

/// The first and last row of a frame.
fn bars(frame: &str) -> (String, String) {
    let lines: Vec<&str> = frame.lines().collect();
    (lines[0].trim_end().to_string(), lines[lines.len() - 1].trim_end().to_string())
}

#[test]
fn top_bar_and_hints_are_never_cut_off() {
    // Found in a real terminal: at 80 columns a ten-character seed and the hint line ran past
    // the right edge and were cut mid-word.
    sts2::init();
    for ch in CHARACTERS {
        for hp in [None, Some(100_000)] {
            let mut sim = Sim::new_run("0123456789", ch, 10);
            if let Some(hp) = hp {
                sim.debug_set_player_hp(hp);
            }
            let mut app = App::new(sim, "unused.save".into());
            app.ui.agent = true;
            for step in 0..400 {
                for (w, h) in SIZES {
                    let frame = app.frame_text(w, h);
                    let (top, hint) = bars(&frame);
                    let what = format!("{ch:?} step {step} at {w}x{h}");
                    // The top bar ends with a whole field, and the essentials are always there.
                    assert!(sts2_tui::fmt::text_width(&top) <= w as usize, "{what}: {top}");
                    let last = if top.contains(" | ") { top.rsplit(" | ").next().unwrap() } else { top.rsplit("  ").next().unwrap() };
                    let whole = last == "AGENT" || last == "Seed 0123456789" || last.starts_with("Floor ") || last.starts_with("Act ") || last == "A10" || last.starts_with("Rel") || last.starts_with("Pot") || last == "Sandbox";
                    assert!(whole, "{what}: the top bar ends in a cut field: {top:?}");
                    assert!(top.contains("HP ") && top.contains("Floor "), "{what}: {top}");
                    if hp.is_none() {
                        assert!(top.contains("Seed 0123456789"), "{what}: the seed is not shown: {top}");
                    }
                    // The hint line is a run of whole items of the long or the short form.
                    if app.ui.message.is_none() {
                        let ok = [true, false].iter().any(|wide| {
                            let full = render::hint_text(&app.ui, *wide);
                            full.strip_prefix(hint.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with("  "))
                        });
                        assert!(ok, "{what}: the hint line is cut inside an item: {hint:?}");
                        assert!(!hint.is_empty(), "{what}: no hints");
                    }
                }
                if !app.agent_step() {
                    break;
                }
            }
        }
    }
}

#[test]
fn a_selection_in_combat_keeps_the_fight_in_view() {
    // Found in a real terminal: the selection was a centred overlay whose boxes cut the combat
    // panels underneath into fragments ("┌ Yo│", "cid│").
    let deck = vec![(CardId::Purity, 0), (CardId::StrikeIronclad, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)];
    let mut app = sandbox(CharacterId::Ironclad, "OVERLAY", Some(deck), vec![], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let purity = app.sim.g.combat().pcs[0].hand.iter().position(|c| app.sim.g.card(*c).id == CardId::Purity).unwrap();
    app.apply(Action::PlayCard { hand: purity as u8, target: None });
    assert_eq!(app.ui.screen.kind, ScreenKind::Choice(SK::Hand));
    for (w, h) in SIZES {
        let (frame, missing) = sts2_tui::fmt::unresolved_in(|| app.frame_text(w, h));
        // Purity's own prompt uses the card's `Cards` variable.
        assert!(missing.is_empty(), "{w}x{h}: unfilled variables {missing:?}");
        assert!(frame.contains("Choose up to 3 cards to Exhaust."), "{w}x{h}:\n{frame}");
        assert!(frame.contains("Picked 0/3"), "{w}x{h}:\n{frame}");
        // The enemy and the player stay on screen, whole.
        let lines: Vec<&str> = frame.lines().collect();
        assert!(lines.iter().any(|l| l.starts_with("┌ Enemies")), "{w}x{h}:\n{frame}");
        assert!(lines.iter().any(|l| l.contains("Big Dummy") && l.contains("9999/9999")), "{w}x{h}:\n{frame}");
        assert!(lines.iter().any(|l| l.starts_with("┌ You ")), "{w}x{h}:\n{frame}");
        // The selection's boxes start at the left edge: nothing of the hand shows through beside them.
        let prompt = lines.iter().find(|l| l.contains("Choose up to 3 cards")).unwrap();
        assert!(prompt.starts_with("│Choose up to 3"), "{w}x{h}: {prompt}");
        for l in &lines {
            let cut = l.char_indices().any(|(i, c)| (c == '│' || c == '┌' || c == '└') && i > 0 && l[..i].chars().last().is_some_and(|p| p.is_alphanumeric()) && !l[..i].contains('│') && !l[..i].contains('┌'));
            assert!(!cut, "{w}x{h}: a panel is cut by another: {l}\n{frame}");
        }
    }
    render_all(&app, "selection in combat");
    // Pick two, take one back, confirm.
    for k in ['1', '3', '1'] {
        if let Some(a) = app.ui.handle_key(&app.sim, Key::Char(k)) {
            app.apply(a);
        }
    }
    assert!(app.frame_text(120, 40).contains("Picked 1/3"));
    let a = app.ui.handle_key(&app.sim, Key::Char('c')).expect("confirm");
    app.apply(a);
    assert_eq!(app.ui.screen.kind, ScreenKind::Combat);
    let lines: Vec<String> = app.ui.log.iter().map(|l| sts2_tui::fmt::plain_text(l)).collect();
    assert!(lines.iter().any(|l| l == "Purity is exhausted") && lines.iter().filter(|l| l.ends_with("is exhausted")).count() == 2, "{lines:?}");
}

#[test]
fn every_source_prompt_fills_its_variables() {
    // Each card whose class has its own selection prompt: the prompt formats with that card's vars.
    sts2::init();
    let mut n = 0;
    for &id in CardId::ALL.iter() {
        let Some(_) = sts2_tui::loc::get("cards", &format!("{}.selectionScreenPrompt", id.slug())) else { continue };
        let mut spec = SandboxSpec::new("PROMPTS", CharacterId::Ironclad);
        spec.deck = Some(vec![(id, 0)]);
        let sim = Sim::sandbox(&spec);
        let card = sim.g.players[0].deck[0];
        let req = sts2::core::exec::ChoiceRequest {
            player: sts2::core::state::PlayerId::P0,
            kind: SK::Hand,
            cards: vec![card],
            option_count: 1,
            min: 0,
            max: 2,
            can_skip: false,
            source: Some(ModelRef::Card(card)),
            prompt: sts2::core::exec::Prompt::Source,
            pile: PileType::Hand,
            groups: Vec::new(),
            items: Vec::new(),
            page: None,
            board: None,
        };
        let (segs, missing) = sts2_tui::fmt::unresolved_in(|| sts2_tui::text::choice_prompt(&sim.g, &req));
        let text = sts2_tui::fmt::plain_text(&segs);
        assert!(missing.is_empty() && !text.contains('?') && !text.contains('{'), "{id:?}: {text} ({missing:?})");
        n += 1;
    }
    assert!(n >= 5, "only {n} cards with a prompt of their own");
}

#[test]
fn small_screen_fixes_from_the_real_terminal() {
    // The legend is titled once.
    let app = run_at_map("LEGEND", CharacterId::Ironclad);
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        assert_eq!(frame.matches("Legend").count(), 1, "{w}x{h}:\n{frame}");
    }
    // An ancient's relic option is described once, not as option text plus relic text.
    sts2::init();
    let mut app = App::new(Sim::new_run("ONCE", CharacterId::Silent, 0), "unused.save".into());
    let (req, _) = app.sim.pending_choice().unwrap();
    let ChoiceItem::EventOption { relic: Some(first), .. } = &req.items[0] else { panic!("Neow offers relics") };
    let name = sts2_tui::text::relic_name(*first);
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        // Once in the option row, once heading the details.
        assert_eq!(frame.matches(name.as_str()).count(), 2, "{w}x{h}:\n{frame}");
        assert!(frame.contains("Ancient Relic"), "{w}x{h}:\n{frame}");
    }
    // An empty log says so.
    app.ui.log.clear();
    app.ui.handle_key(&app.sim, Key::Char('o'));
    for (w, h) in SIZES {
        assert!(app.frame_text(w, h).contains("Nothing has happened yet."));
    }
    app.ui.handle_key(&app.sim, Key::Esc);
    // A potion that cannot be drunk here says why its menu only offers Discard.
    let mut app = run_at_map("MENU", CharacterId::Ironclad);
    give_potion(&mut app, PotionId::DexterityPotion);
    open_potion_menu(&mut app, PotionId::DexterityPotion);
    for (w, h) in SIZES {
        let frame = app.frame_text(w, h);
        assert!(frame.contains("Discard") && frame.contains("Combat only") && frame.contains("Gain 2 Dexterity."), "{w}x{h}:\n{frame}");
    }
}
