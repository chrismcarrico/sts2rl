// PORT-STATUS: done
//! `BladeOfInk` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BladeOfInk.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BladeOfInk : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.FromCard<Shiv>());
//             list.AddRange(HoverTipFactory.FromEnchantment<Inky>());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public BladeOfInk()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         foreach (CardModel item in await Shiv.CreateInHand(Owner, DynamicVars.Cards.IntValue, CombatState))
//         {
//             CardCmd.Enchant<Inky>(item, 1m);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BladeOfInk;

impl Hooks<CardUid> for BladeOfInk {}

impl CardBehavior for BladeOfInk {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let count = cx.card(me).var_int(Var::Cards);
        for item in crate::helpers_silent::create_shivs_in_hand(cx, count)? {
            CardCmd::enchant(cx.g, EnchantmentId::Inky, item, Dec::from_i32(1));
        }

        Ok(())
    }
}
