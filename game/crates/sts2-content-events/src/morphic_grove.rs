// PORT-STATUS: done
//! `MorphicGrove` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/MorphicGrove.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class MorphicGrove : EventModel
// {
//     private const int _transformCount = 2;
//     public override bool IsShared => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(5m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Gold >= 100 && p.Deck.Cards.Count((CardModel c) => c.IsTransformable) >= 2);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Group, "MORPHIC_GROVE.pages.INITIAL.options.GROUP", HoverTipFactory.Static(StaticHoverTip.Transform)),
//             new EventOption(this, Loner, "MORPHIC_GROVE.pages.INITIAL.options.LONER")
//         });
//     }
//     private async Task Loner()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         SetEventFinished(L10NLookup("MORPHIC_GROVE.pages.LONER.description"));
//     }
//     private async Task Group()
//     {
//         await PlayerCmd.LoseGold(Owner.Gold, Owner, GoldLossType.Stolen);
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 2), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Rng, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("MORPHIC_GROVE.pages.GROUP.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct MorphicGrove;

/// `_transformCount`
const TRANSFORM_COUNT: i32 = 2;

impl EventBehavior for MorphicGrove {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "MaxHp", dec!(5));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Gold >= 100 && transformable >= 2)`
        g.player_ids().all(|p| g.player(p).gold >= 100 && g.player(p).deck.iter().filter(|c| card::is_transformable(g, **c)).count() >= 2)
    }

    // MP: `IsShared => true`: one event for the party; its logic runs for the owner.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [EventOption::new("MORPHIC_GROVE.pages.INITIAL.options.GROUP"), EventOption::new("MORPHIC_GROVE.pages.INITIAL.options.LONER")];
        match event::choose_option(cx, me, "MORPHIC_GROVE.pages.INITIAL.description", &options)? {
            0 => {
                // Group
                let gold = cx.player(me).gold;
                PlayerCmd::lose_gold(cx, me, Dec::from_i32(gold))?;
                let list = CardSelectCmd::from_deck_for_transformation(cx, me, Prefs::transform(TRANSFORM_COUNT))?;
                for item in list {
                    CardCmd::transform_to_random(cx, item, RngSel::Event)?;
                }
                event::finish(cx, "MORPHIC_GROVE.pages.GROUP.description")
            }
            _ => {
                // Loner
                let max_hp = event::var(cx.g, "MaxHp");
                CreatureCmd::gain_max_hp(cx, me.creature(), max_hp)?;
                event::finish(cx, "MORPHIC_GROVE.pages.LONER.description")
            }
        }
    }
}
