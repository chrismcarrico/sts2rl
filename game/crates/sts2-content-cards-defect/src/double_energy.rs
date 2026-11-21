// PORT-STATUS: done
//! `DoubleEnergy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DoubleEnergy.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DoubleEnergy : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public DoubleEnergy()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PlayerCmd.GainEnergy(Owner.PlayerCombatState.Energy, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DoubleEnergy;

impl Hooks<CardUid> for DoubleEnergy {}

impl CardBehavior for DoubleEnergy {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let energy = Dec::from_i32(cx.pc(cx.owner(_me)).energy);
        PlayerCmd::gain_energy(cx, cx.owner(_me), energy)?;
        Ok(())
    }
}
