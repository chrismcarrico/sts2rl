// PORT-STATUS: stub
//! `GalvanicPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GalvanicPower.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCardEnteredCombat, AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GalvanicPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("AfflictionTitle", ModelDb.Affliction<Galvanized>().Title.GetFormattedText()));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Galvanized>(Amount);
//     public override async Task BeforeCombatStart()
//     {
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Power);
//             foreach (CardModel item2 in enumerable)
//             {
//                 await CardCmd.Afflict<Galvanized>(item2, Amount);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Affliction == null && card.Type == CardType.Power)
//         {
//             await CardCmd.Afflict<Galvanized>(card, Amount);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Affliction is Galvanized)
//         {
//             VfxCmd.PlayOnCreature(cardPlay.Card.Owner.Creature, "vfx/vfx_attack_lightning");
//             await CreatureCmd.Damage(choiceContext, cardPlay.Card.Owner.Creature, Amount, ValueProp.Unpowered | ValueProp.Move, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GalvanicPower;

impl Hooks<PowerRef> for GalvanicPower {}

impl PowerBehavior for GalvanicPower {
    fn ported(&self) -> bool {
        false
    }
}
