// PORT-STATUS: done
//! `Friendship` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Friendship.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Friendship : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(2m),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Friendship()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, -DynamicVars["StrengthPower"].BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<FriendshipPower>(choiceContext, Owner.Creature, DynamicVars.Energy.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StrengthPower"].UpgradeValueBy(-1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Friendship;

impl Hooks<CardUid> for Friendship {}

impl CardBehavior for Friendship {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), -cx.card(me).var(Var::StrengthPower), Some(cx.owner_creature(me)), Some(me))?;
        PowerCmd::apply(cx, PowerId::FriendshipPower, cx.owner_creature(me), cx.card(me).var(Var::Energy), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
