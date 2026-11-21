// PORT-STATUS: done
//! `RocketPunch` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RocketPunch.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RocketPunch : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(13m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     public RocketPunch()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     public override Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Type != CardType.Status)
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.SetUntilPlayed(0);
//         return Task.CompletedTask;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RocketPunch;

hooks! { impl Hooks<CardUid> for RocketPunch {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid, by_player: bool) -> R {
        // MP-APPROX: `if (creator != Owner) return;` -- the hook only says whether a player created the
        // card (`by_player`), not which one; the creator is taken to be the generated card's owner.
        if !by_player || cx.card(card).owner != cx.card(me).owner {
            return Ok(());
        }
        // MP: `if (card.Owner != Owner) return;` (above)
        if cx.card(card).ty() != CardType::Status {
            return Ok(());
        }
        cx.card_mut(me).cost.set_until_played(0, false);
        Ok(())
    }
}}

impl CardBehavior for RocketPunch {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
