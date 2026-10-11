// PORT-STATUS: stub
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

impl EventBehavior for MorphicGrove {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
