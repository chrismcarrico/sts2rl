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
    for c in "0123456789ecnhjkl ".chars() {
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
        if let Some((_, r)) = app.ui.screen.region(sts2_tui::model::RegionKind::Other) {
            stats.screens.insert(format!("OTHER-ACTIONS:{:?}:{}", app.ui.screen.kind, r.entries.len().min(3)));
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
}

fn run_character(ch: CharacterId, runs: u32) -> Stats {
    sts2::init();
    let mut stats = Stats { steps: 0, screens: BTreeSet::new() };
    for i in 0..runs {
        let seed = format!("TUI{}{i}", ch.name().to_uppercase());
        let asc = [0u8, 10, 5][i as usize % 3];
        let mut app = App::new(Sim::new_run(&seed, ch, asc), "unused.save".into());
        play(&mut app, 0xA11CE + i, 2500, &format!("{ch:?} seed {seed} A{asc}"), &mut stats);
    }
    eprintln!("{ch:?}: {runs} runs, {} steps, screens seen: {:?}", stats.steps, stats.screens);
    assert!(stats.steps > 50, "{ch:?}: the runs were suspiciously short");
    for s in ["Map", "Event"] {
        assert!(stats.screens.contains(s), "{ch:?}: never saw the {s} screen");
    }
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
    assert_eq!(app.sim.g.combat().energy, 2);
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
    let strike = g.combat().hand.iter().copied().find(|c| g.card(*c).id == CardId::StrikeIronclad).unwrap();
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
    assert!(app.sim.g.player.potions[0].is_none());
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
    assert_eq!(sim.g.player.character, CharacterId::Silent);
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
        let slot = app.sim.g.player.potions.iter().position(|p| p.is_some()).unwrap() as u8;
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
