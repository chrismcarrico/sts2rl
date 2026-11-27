// PORT-STATUS: done
//! `PactsEnd` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PactsEnd.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PactsEnd : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(17m, ValueProp.Move),
//         new CardsVar(3)
//     });
//     protected override bool ShouldGlowGoldInternal => CanDealDamage;
//     private bool CanDealDamage => CardPile.GetCards(Owner, PileType.Exhaust).Count() >= DynamicVars.Cards.IntValue;
//     public PactsEnd()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (CanDealDamage)
//         {
//             await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//                 .WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character))
//                 .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//                 .WithHitVfxSpawnedAtBase()
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(6m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PactsEnd;

impl Hooks<CardUid> for PactsEnd {}

impl CardBehavior for PactsEnd {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // `CanDealDamage`
        if cx.pc(cx.owner(me)).exhaust.len() as i32 >= cx.card(me).var_int(Var::Cards) {
            DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        }
        Ok(())
    }
}
