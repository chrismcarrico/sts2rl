// PORT-STATUS: done
//! `Alignment` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Alignment.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Alignment : CardModel
// {
//     public override int CanonicalStarCost => 3;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Alignment()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Alignment;

impl Hooks<CardUid> for Alignment {}

impl CardBehavior for Alignment {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PlayerCmd::gain_energy(cx, cx.owner(me), Dec::from_i32(cx.card(me).var_int(Var::Energy)))
    }
}
