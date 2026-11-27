// PORT-STATUS: done
//! `Fetch` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Fetch.cs`
//
// Other overrides: CanonicalTags, ShouldGlowRedInternal, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Fetch : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override bool ShouldGlowGoldInternal => !HasBeenPlayedThisTurn;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new OstyDamageVar(3m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     private bool HasBeenPlayedThisTurn => CombatManager.Instance.History.CardPlaysFinished.Any((CardPlayFinishedEntry e) => e.CardPlay.Card == this && e.HappenedThisTurn(CombatState));
//     public Fetch()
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
//             if (!HasBeenPlayedThisTurn)
//             {
//                 await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fetch;

impl Hooks<CardUid> for Fetch {}

/// `HasBeenPlayedThisTurn`
fn has_been_played_this_turn(g: &Game, me: CardUid) -> bool {
    g.card_plays_finished().any(|(e, play)| play.card == me && e.happened_this_turn(g))
}

impl CardBehavior for Fetch {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
            if !has_been_played_this_turn(cx.g, me) {
                CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
            }
        }
        Ok(())
    }
}
