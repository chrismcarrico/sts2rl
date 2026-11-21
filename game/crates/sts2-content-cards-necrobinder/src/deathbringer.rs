// PORT-STATUS: done
//! `Deathbringer` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Deathbringer.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Deathbringer : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<DoomPower>(21m),
//         new PowerVar<WeakPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<DoomPower>(),
//         HoverTipFactory.FromPower<WeakPower>()
//     });
//     public Deathbringer()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<DoomPower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Doom.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<WeakPower>(choiceContext, CombatState.HittableEnemies, DynamicVars.Weak.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Doom.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Deathbringer;

impl Hooks<CardUid> for Deathbringer {}

impl CardBehavior for Deathbringer {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let enemies = cx.hittable_enemies();
        PowerCmd::apply_all(cx, PowerId::DoomPower, &enemies, cx.card(me).var(Var::DoomPower), Some(cx.owner_creature(me)), Some(me))?;
        // `CombatState.HittableEnemies` is evaluated again for the second call.
        let enemies = cx.hittable_enemies();
        PowerCmd::apply_all(cx, PowerId::WeakPower, &enemies, cx.card(me).var(Var::WeakPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
