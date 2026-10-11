// PORT-STATUS: blocked
//! `VoidForm` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/VoidForm.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class VoidForm : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Ethereal);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<VoidFormPower>(2m));
//     public VoidForm()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<VoidFormPower>(choiceContext, Owner.Creature, DynamicVars["VoidFormPower"].BaseValue, Owner.Creature, this);
//         PlayerCmd.EndTurn(Owner, canBackOut: false);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Ethereal);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

pub struct VoidForm;

impl Hooks<CardUid> for VoidForm {}

impl CardBehavior for VoidForm {
    fn ported(&self) -> bool {
        false
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::VoidFormPower, cx.card(me).var(Var::VoidFormPower))?;
        // BLOCKED(core): player-cmd-end-turn
        // `PlayerCmd.EndTurn(Owner, canBackOut: false)` marks the player ready to end the turn; the
        // turn then ends once this card play has finished. `combat::end_player_turn` runs the whole
        // end of turn synchronously and cannot be called from inside a card play.
        Ok(())
    }
}
