// PORT-STATUS: done
//! `GoForTheEyes` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GoForTheEyes.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GoForTheEyes : CardModel
// {
//     protected override bool ShouldGlowGoldInternal
//     {
//         get
//         {
//             if (CombatState == null)
//             {
//                 return false;
//             }
//             return CombatState.HittableEnemies.Any((Creature e) => e.Monster?.IntendsToAttack ?? false);
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new PowerVar<WeakPower>(1m)
//     });
//     public GoForTheEyes()
//         : base(0, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         if (cardPlay.Target.Monster.IntendsToAttack)
//         {
//             await PowerCmd.Apply<WeakPower>(choiceContext, cardPlay.Target, DynamicVars.Weak.BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Weak.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GoForTheEyes;

impl Hooks<CardUid> for GoForTheEyes {}

impl CardBehavior for GoForTheEyes {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        // cardPlay.Target.Monster.IntendsToAttack
        if monster::intends_to_attack(cx.g, target) {
            PowerCmd::apply(cx, PowerId::WeakPower, target, cx.card(me).var(Var::WeakPower), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
