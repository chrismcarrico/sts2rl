// PORT-STATUS: done
//! `Genesis` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Genesis.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Genesis : CardModel
// {
//     private const string _starsPerTurnKey = "StarsPerTurn";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("StarsPerTurn", 2m));
//     public Genesis()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<GenesisPower>(choiceContext, Owner.Creature, DynamicVars["StarsPerTurn"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StarsPerTurn"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

pub struct Genesis;

impl Hooks<CardUid> for Genesis {}

impl CardBehavior for Genesis {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::GenesisPower, cx.card(me).var(Var::StarsPerTurn))?;
        Ok(())
    }
}
