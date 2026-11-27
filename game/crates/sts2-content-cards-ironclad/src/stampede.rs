// PORT-STATUS: done
//! `Stampede` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stampede.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stampede : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 1m));
//     public Stampede()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<StampedePower>(choiceContext, Owner.Creature, DynamicVars["Power"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stampede;

impl Hooks<CardUid> for Stampede {}

impl CardBehavior for Stampede {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::StampedePower, cx.owner_creature(me), cx.card(me).var(Var::Power), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
