// PORT-STATUS: done
//! `Ftl` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Ftl.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Ftl : CardModel
// {
//     private const string _playMaxKey = "PlayMax";
//     protected override bool ShouldGlowGoldInternal => CanDrawCard;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new IntVar("PlayMax", 3m),
//         new CardsVar(1)
//     });
//     private bool CanDrawCard
//     {
//         get
//         {
//             int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner == Owner);
//             return num < DynamicVars["PlayMax"].IntValue;
//         }
//     }
//     public Ftl()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         if (CanDrawCard)
//         {
//             await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars["PlayMax"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ftl;

impl Hooks<CardUid> for Ftl {}

/// `CanDrawCard`
fn can_draw_card(g: &Game, me: CardUid) -> bool {
    // MP: `e.CardPlay.Card.Owner == Owner`
    let owner = g.owner(me);
    let num = g.card_plays_finished().filter(|(e, p)| e.happened_this_turn(g) && g.card(p.card).owner == owner).count() as i32;
    num < g.card(me).var_int(Var::PlayMax)
}

impl CardBehavior for Ftl {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        if can_draw_card(cx.g, me) {
            CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        }
        Ok(())
    }
}
