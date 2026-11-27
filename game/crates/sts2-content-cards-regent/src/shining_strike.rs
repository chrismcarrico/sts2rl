// PORT-STATUS: done
//! `ShiningStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ShiningStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ShiningStrike : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(8m, ValueProp.Move),
//         new StarsVar(2)
//     });
//     public ShiningStrike()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_starry_impact")
//             .Execute(choiceContext);
//         await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         if (!Keywords.Contains(CardKeyword.Exhaust) && !ExhaustOnNextPlay)
//         {
//             await CardPileCmd.Add(this, PileType.Draw, CardPilePosition.Top);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct ShiningStrike;

impl Hooks<CardUid> for ShiningStrike {}

impl CardBehavior for ShiningStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        PlayerCmd::gain_stars(cx, cx.owner(me), cx.card(me).var(Var::Stars))?;
        if !card::has_keyword(cx.g, me, Keywords::EXHAUST) && !cx.card(me).exhaust_on_next_play {
            CardPileCmd::add(cx, me, PileType::Draw, CardPilePosition::Top, None)?;
        }
        Ok(())
    }
}
