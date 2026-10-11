// PORT-STATUS: stub
//! `WitheringPresencePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WitheringPresencePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType, DisplayAmount, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WitheringPresencePower : PowerModel
// {
//     private const int _baseCardsLeft = 6;
//     private const string _cardsLeftKey = "CardsLeft";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["CardsLeft"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardsLeft", 6m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             Wither wither = (Wither)ModelDb.Card<Wither>().ToMutable();
//             if (Owner.Monster is Aeonglass aeonglass)
//             {
//                 aeonglass.MatchWitherToUpgradeCount(wither);
//             }
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.FromCard(wither));
//             list.AddRange(ModelDb.Card<Wither>().HoverTips);
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Target.Player)
//         {
//             DynamicVars["CardsLeft"].BaseValue--;
//             InvokeDisplayAmountChanged();
//             if (DynamicVars["CardsLeft"].IntValue <= 0)
//             {
//                 await Cmd.Wait(0.5f);
//                 await CardPileCmd.AddToCombatAndPreview<Wither>(cardPlay.Card.Owner.Creature, PileType.Hand, 1, null);
//                 Flash();
//                 DynamicVars["CardsLeft"].BaseValue = 6m;
//                 InvokeDisplayAmountChanged();
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WitheringPresencePower;

impl Hooks<PowerRef> for WitheringPresencePower {}

impl PowerBehavior for WitheringPresencePower {
    fn ported(&self) -> bool {
        false
    }
}
