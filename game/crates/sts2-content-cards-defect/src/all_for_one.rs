// PORT-STATUS: done
//! `AllForOne` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/AllForOne.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class AllForOne : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public AllForOne()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "blunt_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//         IEnumerable<CardModel> enumerable = PileType.Discard.GetPile(Owner).Cards.Where(Filter).ToList();
//         foreach (CardModel item in enumerable)
//         {
//             await CardPileCmd.Add(item, PileType.Hand);
//         }
//     }
//     private bool Filter(CardModel card)
//     {
//         bool flag = card.EnergyCost.GetWithModifiers(CostModifiers.All) == 0 && !card.EnergyCost.CostsX;
//         bool flag2 = flag;
//         if (flag2)
//         {
//             CardType type = card.Type;
//             bool flag3 = (uint)(type - 1) <= 2u;
//             flag2 = flag3;
//         }
//         return flag2;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AllForOne;

impl Hooks<CardUid> for AllForOne {}

/// `Filter(card)`
fn filter(g: &Game, c: CardUid) -> bool {
    let flag = card::cost(g, c) == 0 && !g.card(c).cost.costs_x;
    // `(uint)(type - 1) <= 2u`: Attack, Skill or Power.
    flag && matches!(g.card(c).ty(), CardType::Attack | CardType::Skill | CardType::Power)
}

impl CardBehavior for AllForOne {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let enumerable: Vec<CardUid> = cx.pc(cx.owner(me)).discard.iter().copied().filter(|&c| filter(cx.g, c)).collect();
        for item in enumerable {
            CardPileCmd::add_to(cx, item, PileType::Hand)?;
        }
        Ok(())
    }
}
