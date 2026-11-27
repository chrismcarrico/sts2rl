// PORT-STATUS: done
//! `GlimpseBeyond` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GlimpseBeyond.cs`
//
// Other overrides: MultiplayerConstraint, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GlimpseBeyond : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public GlimpseBeyond()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.AllAllies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         IEnumerable<Creature> enumerable = from c in CombatState.GetTeammatesOf(Owner.Creature)
//             where c != null && c.IsAlive && c.IsPlayer
//             select c;
//         foreach (Creature creature in enumerable)
//         {
//             List<Soul> cards = Soul.Create(creature.Player, DynamicVars.Cards.IntValue, CombatState).ToList();
//             IReadOnlyList<CardPileAddResult> results = await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Draw, Owner, CardPilePosition.Random);
//             if (LocalContext.IsMe(creature))
//             {
//                 CardCmd.PreviewCardPileAdd(results);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GlimpseBeyond;

impl Hooks<CardUid> for GlimpseBeyond {}

// Multiplayer only (`MultiplayerConstraint`).
impl CardBehavior for GlimpseBeyond {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // MP: `GetTeammatesOf(Owner.Creature).Where(c => c.IsAlive && c.IsPlayer)`; each living player gets
        // Souls of its own in its draw pile
        let creatures: Vec<CreatureId> =
            cx.teammates_of(cx.owner_creature(me)).into_iter().filter(|&c| cx.is_alive(c) && cx.creature(c).is_player).collect();
        for creature in creatures {
            let player = cx.player_of(creature).expect("creature.Player");
            let cards = shared::soul::create(cx.g, player, cx.card(me).var_int(Var::Cards));
            // MP: `creator` is `Owner`, the player who played the card, also for a teammate's Souls.
            let creator = Some(cx.owner(me));
            CardPileCmd::add_generated_cards_to_combat_by(cx, &cards, PileType::Draw, creator, CardPilePosition::Random)?;
            // MP-OK: `if (LocalContext.IsMe(creature)) CardCmd.PreviewCardPileAdd(results)` is UI only
        }
        Ok(())
    }
}
