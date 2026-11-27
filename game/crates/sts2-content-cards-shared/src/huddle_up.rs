// PORT-STATUS: done
//! `HuddleUp` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HuddleUp.cs`
//
// Other overrides: MultiplayerConstraint, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HuddleUp : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public HuddleUp()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AllAllies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<Creature> enumerable = from c in CombatState.GetTeammatesOf(Owner.Creature)
//             where c != null && c.IsAlive && c.IsPlayer
//             select c;
//         foreach (Creature item in enumerable)
//         {
//             await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, item.Player);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HuddleUp;

impl Hooks<CardUid> for HuddleUp {}

// Multiplayer only (`MultiplayerConstraint`): every living player draws.
impl CardBehavior for HuddleUp {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        // MP: `GetTeammatesOf(Owner.Creature).Where(c => c.IsAlive && c.IsPlayer)`, each draws for `item.Player`
        let enumerable: Vec<CreatureId> = cx.teammates_of(p).into_iter().filter(|&c| cx.is_alive(c) && cx.creature(c).is_player).collect();
        for item in enumerable {
            let player = cx.player_of(item).expect("item.Player");
            CardPileCmd::draw(cx, player, cx.card(me).var(Var::Cards), false)?;
        }
        Ok(())
    }
}
