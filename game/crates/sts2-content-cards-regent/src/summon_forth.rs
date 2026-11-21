// PORT-STATUS: done
//! `SummonForth` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SummonForth.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SummonForth : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(8));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.AddRange(HoverTipFactory.FromForge());
//             list.Add(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public SummonForth()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         IEnumerable<SovereignBlade> cards = Owner.PlayerCombatState.AllCards.OfType<SovereignBlade>().Where((SovereignBlade c) =>
//         {
//             CardPile? pile = c.Pile;
//             return pile == null || pile.Type != PileType.Hand;
//         });
//         await CardPileCmd.Add(cards, PileType.Hand);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Forge.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::forge_var;

pub struct SummonForth;

impl Hooks<CardUid> for SummonForth {}

impl CardBehavior for SummonForth {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // LAZY: the enumerable is first evaluated inside `CardPileCmd.Add`; nothing mutates in between.
        // `PlayerCombatState.AllCards.OfType<SovereignBlade>().Where(c => c.Pile?.Type != PileType.Hand)`
        let cb = cx.combat();
        let cards: Vec<CardUid> = ALL_PILES
            .iter()
            .flat_map(|p| cb.pcs[cx.owner(me).idx()].pile(*p).iter().copied())
            .filter(|&c| cx.card(c).id == CardId::SovereignBlade && cx.card(c).pile != PileType::Hand)
            .collect();
        CardPileCmd::add_many(cx, &cards, PileType::Hand, CardPilePosition::Bottom, None)?;
        forge_var(cx, me)
    }
}
