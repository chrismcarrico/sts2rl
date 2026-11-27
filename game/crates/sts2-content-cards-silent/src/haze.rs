// PORT-STATUS: done
//! `Haze` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Haze.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Haze : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Sly);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public Haze()
//         : base(3, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         SpawnVfx();
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, hittableEnemy, DynamicVars.Poison.BaseValue, Owner.Creature, this);
//         }
//     }
//     private void SpawnVfx()
//     {
//         Node node = NCombatRoom.Instance?.CombatVfxContainer;
//         if (node == null)
//         {
//             return;
//         }
//         NSmokyVignetteVfx child = NSmokyVignetteVfx.Create(new Color(0.8f, 0.8f, 0.3f, 0.66f), new Color(0f, 4f, 0f, 0.33f));
//         node.AddChildSafely(child);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             node.AddChildSafely(NSmokePuffVfx.Create(hittableEnemy, NSmokePuffVfx.SmokePuffColor.Green));
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Poison.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Haze;

impl Hooks<CardUid> for Haze {}

impl CardBehavior for Haze {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::PoisonPower, enemy, cx.card(me).var(Var::PoisonPower), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
