// PORT-STATUS: done
//! `NeowsFury` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/NeowsFury.cs`
//
// Other overrides: CanBeGeneratedInCombat, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class NeowsFury : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new CardsVar(2)
//     });
//     public NeowsFury()
//         : base(1, CardType.Attack, CardRarity.Ancient, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int num = Math.Min(DynamicVars.Cards.IntValue, CardPile.MaxCardsInHand - PileType.Hand.GetPile(Owner).Cards.Count);
//         if (num > 0)
//         {
//             await CardPileCmd.Add(await CardSelectCmd.FromCombatPile(choiceContext, PileType.Discard.GetPile(Owner), Owner, new CardSelectorPrefs(SelectionScreenPrompt, 0, num)), PileType.Hand);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NeowsFury;

impl Hooks<CardUid> for NeowsFury {}

impl CardBehavior for NeowsFury {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        let num = cx.card(me).var_int(Var::Cards).min(crate::helpers_cards_shared::free_hand_slots(cx.g, me));
        if num > 0 {
            let sel = CardSelectCmd::from_combat_pile(cx, cx.owner(me), PileType::Discard, Prefs::range(Prompt::Source, 0, num), None)?;
            CardPileCmd::add_many(cx, &sel, PileType::Hand, CardPilePosition::Bottom, None)?;
        }
        Ok(())
    }
}
