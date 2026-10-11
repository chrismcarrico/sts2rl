// PORT-STATUS: done
//! `DrainPower` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DrainPower.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DrainPower : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new CardsVar(2)
//     });
//     public DrainPower()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         IEnumerable<CardModel> enumerable = PileType.Discard.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).TakeRandom(DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardSelection);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//             CardCmd.Preview(item);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrainPower;

impl Hooks<CardUid> for DrainPower {}

impl CardBehavior for DrainPower {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        // LAZY: `Where(IsUpgradable).TakeRandom(n, rng)` is materialised by the `foreach`, i.e. after the attack.
        // `TakeRandom` = `ToList().UnstableShuffle(rng).Take(n)`.
        let mut list: Vec<CardUid> = cx.combat().discard.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
        cx.rng(Stream::CombatCardSelection).shuffle(&mut list);
        let n = cx.card(me).var_int(Var::Cards).max(0) as usize;
        for item in list.into_iter().take(n) {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
