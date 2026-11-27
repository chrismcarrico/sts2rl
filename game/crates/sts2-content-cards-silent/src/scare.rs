// PORT-STATUS: done
//! `Scare` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Scare.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Scare : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public Scare()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<WeakPower>(choiceContext, hittableEnemy, 1m, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Scare;

impl Hooks<CardUid> for Scare {}

impl CardBehavior for Scare {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::WeakPower, enemy, Dec::from_i32(1), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
