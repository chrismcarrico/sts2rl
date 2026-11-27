// PORT-STATUS: done
//! `GamblersBrew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/GamblersBrew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class GamblersBrew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("a19f91"));
//         List<CardModel> list = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), null, this)).ToList();
//         await CardCmd.DiscardAndDraw(choiceContext, list, list.Count);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GamblersBrew;

impl Hooks<PotionRef> for GamblersBrew {}

impl PotionBehavior for GamblersBrew {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let list = CardSelectCmd::from_hand_for_discard(cx, cx.owner(me), Prefs::range(Prompt::Source, 0, 999_999_999), None, ModelRef::Potion(me))?;
        CardCmd::discard_and_draw(cx, &list, list.len() as i32)
    }
}
