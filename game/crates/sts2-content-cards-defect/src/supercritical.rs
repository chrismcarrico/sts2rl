// PORT-STATUS: done
//! `Supercritical` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Supercritical.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Supercritical : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(4));
//     public Supercritical()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Supercritical;

impl Hooks<CardUid> for Supercritical {}

impl CardBehavior for Supercritical {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        Ok(())
    }
}
