// PORT-STATUS: done
//! `FlashOfSteel` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FlashOfSteel.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FlashOfSteel : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     public FlashOfSteel()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NThinSliceVfx.Create(cardPlay.Target));
//         float num = Owner.Character.AttackAnimDelay;
//         if (SaveManager.Instance.PrefsSave.FastMode == FastModeType.Normal)
//         {
//             num += 0.2f;
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithAttackerAnim("Attack", num)
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlashOfSteel;

impl Hooks<CardUid> for FlashOfSteel {}

impl CardBehavior for FlashOfSteel {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
