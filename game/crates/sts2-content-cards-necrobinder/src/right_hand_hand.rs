// PORT-STATUS: done
//! `RightHandHand` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RightHandHand.cs`
//
// Hooks overridden in C#: AfterCardPlayedLate
// Other overrides: CanonicalTags, ShouldGlowRedInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RightHandHand : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new OstyDamageVar(4m, ValueProp.Move),
//         new EnergyVar(2)
//     });
//     public RightHandHand()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     public override async Task AfterCardPlayedLate(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= DynamicVars.Energy.IntValue)
//         {
//             CardPile? pile = Pile;
//             if (pile != null && pile.Type == PileType.Discard)
//             {
//                 await CardPileCmd.Add(this, PileType.Hand);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RightHandHand;

hooks! { impl Hooks<CardUid> for RightHandHand {
    fn after_card_played_late(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner && ...`
        if cx.card(play.card).owner == cx.owner(me)
            && play.resources.energy_value >= cx.card(me).var_int(Var::Energy)
            && cx.card(me).pile == PileType::Discard
        {
            CardPileCmd::add_to(cx, me, PileType::Hand)?;
        }
        Ok(())
    }
}}

impl CardBehavior for RightHandHand {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
        }
        Ok(())
    }
}
