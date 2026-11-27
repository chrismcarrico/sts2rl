// PORT-STATUS: done
//! `BorrowedTime` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BorrowedTime.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BorrowedTime : CardModel
// {
//     private const string _extraCostKey = "ExtraCost";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(4),
//         new EnergyVar("ExtraCost", 1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public BorrowedTime()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         await PowerCmd.Apply<BorrowedTimePower>(choiceContext, Owner.Creature, DynamicVars["ExtraCost"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BorrowedTime;

impl Hooks<CardUid> for BorrowedTime {}

impl CardBehavior for BorrowedTime {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PlayerCmd::gain_energy(cx, cx.owner(me), cx.card(me).var(Var::Energy))?;
        PowerCmd::apply(cx, PowerId::BorrowedTimePower, cx.owner_creature(me), cx.card(me).var(Var::ExtraCost), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
