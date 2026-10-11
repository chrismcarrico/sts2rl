//! Slay the Spire 2 simulator: the engine core plus all content, behind one API.
//!
//! ```no_run
//! use sts2::*;
//! let mut sim = Sim::sandbox(&SandboxSpec::new("SEED", CharacterId::Ironclad));
//! sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
//! while sim.in_combat() {
//!     let a = sim.legal_actions()[0];
//!     sim.step(a);
//! }
//! ```

pub use sts2_core as core;
pub use sts2_core::api::*;
pub use sts2_core::exec::{ChoiceRequest, LogEvent, SelectKind};
pub use sts2_core::gen::*;
pub use sts2_core::state::*;
pub use sts2_core::types::*;

/// Installs the content registry. Idempotent; called automatically by the constructors here.
pub fn init() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut r = sts2_core::registry::Registry::new();
        sts2_content_powers::register(&mut r);
        sts2_content_cards_ironclad::register(&mut r);
        sts2_content_cards_silent::register(&mut r);
        sts2_content_cards_defect::register(&mut r);
        sts2_content_cards_necrobinder::register(&mut r);
        sts2_content_cards_regent::register(&mut r);
        sts2_content_cards_shared::register(&mut r);
        sts2_content_relics::register(&mut r);
        sts2_content_monsters::register(&mut r);
        sts2_content_misc::register(&mut r);
        sts2_content_events::register(&mut r);
        sts2_core::registry::install(r);
    });
}
