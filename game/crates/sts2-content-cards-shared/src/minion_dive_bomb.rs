// PORT-STATUS: done
//! `MinionDiveBomb` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MinionDiveBomb.cs`
//
// Other overrides: CanonicalTags, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MinionDiveBomb : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Minion };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(13m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public MinionDiveBomb()
//         : base(0, CardType.Attack, CardRarity.Token, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).WithAttackerAnim("Cast", 1f)
//             .Targeting(cardPlay.Target)
//             .WithAttackerFx(() => NMinionDiveBombVfx.Create(Owner.Creature, cardPlay.Target))
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MinionDiveBomb;

impl Hooks<CardUid> for MinionDiveBomb {}

impl CardBehavior for MinionDiveBomb {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        Ok(())
    }
}
