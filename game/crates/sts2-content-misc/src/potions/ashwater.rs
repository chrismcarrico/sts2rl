// PORT-STATUS: done
//! `Ashwater` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/Ashwater.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class Ashwater : PotionModel
// {
//     private readonly Color _tint = new Color("83ebdf");
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, _tint);
//         foreach (CardModel item in await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), context: choiceContext, player: Owner, filter: null, source: this))
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ashwater;

impl Hooks<PotionRef> for Ashwater {}

impl PotionBehavior for Ashwater {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let source = ModelRef::Potion(me);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::range(Prompt::Source, 0, 999_999_999), None, source)?;
        for item in sel {
            CardCmd::exhaust(cx, item, false)?;
        }
        Ok(())
    }
}
