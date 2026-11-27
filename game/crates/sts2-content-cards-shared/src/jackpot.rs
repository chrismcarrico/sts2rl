// PORT-STATUS: done
//! `Jackpot` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Jackpot.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Jackpot : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(25m, ValueProp.Move),
//         new CardsVar(3)
//     });
//     public Jackpot()
//         : base(3, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         IEnumerable<CardModel> forCombat = CardFactory.GetForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint).Where((CardModel c) =>
//         {
//             CardEnergyCost energyCost = c.EnergyCost;
//             return energyCost != null && energyCost.Canonical == 0 && !energyCost.CostsX;
//         }), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in forCombat)
//         {
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(item);
//             }
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Jackpot;

impl Hooks<CardUid> for Jackpot {}

impl CardBehavior for Jackpot {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        // `energyCost.Canonical == 0 && !energyCost.CostsX`
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(me))
            .into_iter()
            .filter(|c| {
                let d = c.def();
                d.cost == 0 && !d.cost_x
            })
            .collect();
        let count = cx.card(me).var_int(Var::Cards).max(0) as usize;
        let for_combat = CardFactory::get_for_combat(cx.g, cx.owner(me), &pool, count, Stream::CombatCardGeneration);
        for item in for_combat {
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, item);
            }
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
