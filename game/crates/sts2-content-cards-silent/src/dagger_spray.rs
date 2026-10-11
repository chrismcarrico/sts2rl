// PORT-STATUS: done
//! `DaggerSpray` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DaggerSpray.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DaggerSpray : CardModel
// {
//     private const string _daggerSpraySfx = "event:/sfx/characters/silent/silent_dagger_spray";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(4m, ValueProp.Move));
//     public DaggerSpray()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         SfxCmd.Play("event:/sfx/characters/silent/silent_dagger_spray");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithAttackerFx(() => NDaggerSprayFlurryVfx.Create(Owner.Creature, new Color("#b1ccca"), goingRight: true))
//             .BeforeDamage(() =>
//             {
//                 IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//                 foreach (Creature item in hittableEnemies)
//                 {
//                     NDaggerSprayImpactVfx child = NDaggerSprayImpactVfx.Create(item, new Color("#b1ccca"), goingRight: true);
//                     NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//                 }
//                 return Task.CompletedTask;
//             })
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DaggerSpray;

impl Hooks<CardUid> for DaggerSpray {}

impl CardBehavior for DaggerSpray {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(2).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
