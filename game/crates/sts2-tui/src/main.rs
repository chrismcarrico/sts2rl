//! `sts2-tui`: play the Slay the Spire 2 simulator in a terminal.

use std::io::{self, IsTerminal, Stdout};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use sts2_tui::app::{self, App, Options};
use sts2_tui::render;
use sts2_tui::ui::Key;

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
}

/// Restores the terminal when dropped, including during a panic unwind.
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<(TerminalGuard, Terminal<CrosstermBackend<Stdout>>)> {
        // A panic anywhere (engine included) must not leave the terminal in raw mode.
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            previous(info);
        }));
        enable_raw_mode()?;
        let guard = TerminalGuard;
        execute!(io::stdout(), EnterAlternateScreen, crossterm::cursor::Hide)?;
        let terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        Ok((guard, terminal))
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

fn translate(k: KeyEvent) -> Option<Key> {
    if k.kind == KeyEventKind::Release {
        return None;
    }
    if k.modifiers.contains(KeyModifiers::CONTROL) {
        return match k.code {
            KeyCode::Char('c') => Some(Key::Char('\u{3}')),
            _ => None,
        };
    }
    Some(match k.code {
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::Backspace => Key::Esc,
        KeyCode::Char(c) => Key::Char(c),
        _ => return None,
    })
}

fn run(app: &mut App, opts: &Options) -> io::Result<()> {
    let (_guard, mut terminal) = TerminalGuard::enter()?;
    let delay = Duration::from_millis(opts.delay_ms);
    let mut next_agent = Instant::now() + delay;
    loop {
        terminal.draw(|f| render::draw(f, &app.sim, &app.ui))?;
        if app.quit {
            return Ok(());
        }
        let timeout = if opts.agent && app.running() { next_agent.saturating_duration_since(Instant::now()) } else { Duration::from_millis(250) };
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(k) => match translate(k) {
                    // Ctrl-C always quits.
                    Some(Key::Char('\u{3}')) => return Ok(()),
                    Some(key) => app.on_key(key),
                    None => {}
                },
                Event::Resize(..) => {}
                _ => {}
            }
        } else if opts.agent && app.running() && Instant::now() >= next_agent {
            app.agent_step();
            next_agent = Instant::now() + delay;
        }
    }
}

fn main() -> ExitCode {
    let opts = match app::parse_args(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("sts2-tui: {e}\n\n{}", app::USAGE);
            return ExitCode::from(2);
        }
    };
    if opts.help {
        println!("{}", app::USAGE);
        return ExitCode::SUCCESS;
    }
    let sim = match app::new_sim(&opts) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("sts2-tui: {e}");
            return ExitCode::from(2);
        }
    };
    let mut app = App::new(sim, opts.save.clone());
    app.ui.agent = opts.agent;
    if let Some((w, h)) = opts.print {
        for _ in 0..opts.steps {
            if !app.agent_step() {
                break;
            }
        }
        for k in &opts.keys {
            app.on_key(*k);
        }
        print!("{}", app.frame_text(w, h));
        return ExitCode::SUCCESS;
    }
    if !io::stdout().is_terminal() {
        eprintln!("sts2-tui: stdout is not a terminal (use --print WxH for a text frame)");
        return ExitCode::from(2);
    }
    if let Err(e) = run(&mut app, &opts) {
        eprintln!("sts2-tui: {e}");
        return ExitCode::FAILURE;
    }
    println!("Seed: {}", app.sim.g.seed_string);
    ExitCode::SUCCESS
}
