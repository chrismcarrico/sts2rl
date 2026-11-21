// PORT-STATUS: done
//! `FlakCannon` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FlakCannon.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FlakCannon : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(8m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) => GetStatuses(card.Owner).Count())
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public FlakCannon()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         List<CardModel> list = GetStatuses(Owner).ToList();
//         int statusCount = (int)((CalculatedVar)DynamicVars["CalculatedHits"]).Calculate(cardPlay.Target);
//         foreach (CardModel item in list)
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(statusCount).FromCard(this)
//             .TargetingRandomOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     private static IEnumerable<CardModel> GetStatuses(Player owner)
//     {
//         return owner.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Status && c.Pile.Type != PileType.Exhaust);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlakCannon;

impl Hooks<CardUid> for FlakCannon {}

/// `GetStatuses(owner)`
fn get_statuses(g: &Game, owner: PlayerId) -> Vec<CardUid> {
    let mut out = Vec::new();
    for pile in ALL_PILES {
        for &c in g.pc(owner).pile(pile) {
            if g.card(c).ty() == CardType::Status && g.card(c).pile != PileType::Exhaust {
                out.push(c);
            }
        }
    }
    out
}

impl CardBehavior for FlakCannon {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let list = get_statuses(cx.g, cx.owner(me));
        let status_count = vars::calculate_int(cx.g, me, Var::CalculatedHits, play.target);
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
        }
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(status_count).from_card(me).targeting_random_opponents(true).execute(cx)?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(get_statuses(g, g.owner(_me)).len() as i32)
    }
}
