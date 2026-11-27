// PORT-STATUS: done
//! `TouchOfInsanity` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/TouchOfInsanity.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class TouchOfInsanity : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel c) => c.CostsEnergyOrStars(includeGlobalModifiers: false) || c.CostsEnergyOrStars(includeGlobalModifiers: true), source: this)).FirstOrDefault()?.SetToFreeThisCombat();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TouchOfInsanity;

impl Hooks<PotionRef> for TouchOfInsanity {}

impl PotionBehavior for TouchOfInsanity {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let filter = |g: &Game, c: CardUid| card::costs_energy_or_stars(g, c, false) || card::costs_energy_or_stars(g, c, true);
        let selected = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Potion(me))?.first().copied();
        if let Some(c) = selected {
            cx.card_mut(c).set_to_free_this_combat();
        }
        Ok(())
    }
}
