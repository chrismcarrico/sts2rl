// PORT-STATUS: done
//! `Shatter` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Shatter.cs`
//
// Other overrides: OrbEvokeType, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Shatter : CardModel
// {
//     public override OrbEvokeType OrbEvokeType => OrbEvokeType.All;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Evoke));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public Shatter()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int orbCount = Owner.PlayerCombatState.OrbQueue.Orbs.Count;
//         for (int i = 0; i < orbCount; i++)
//         {
//             await OrbCmd.EvokeNext(choiceContext, Owner, dequeue: false);
//             await OrbCmd.EvokeNext(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shatter;

impl Hooks<CardUid> for Shatter {}

impl CardBehavior for Shatter {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        let orb_count = cx.pc(cx.owner(me)).orbs.len();
        for _ in 0..orb_count {
            OrbCmd::evoke_next(cx, cx.owner(me), false)?;
            OrbCmd::evoke_next(cx, cx.owner(me), true)?;
        }
        Ok(())
    }
}
