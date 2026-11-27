// PORT-STATUS: done
//! `LegionOfBone` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/LegionOfBone.cs`
//
// Other overrides: CanonicalKeywords, MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class LegionOfBone : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(6m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public LegionOfBone()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.AllAllies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         IEnumerable<Creature> enumerable = CombatState.PlayerCreatures.Where((Creature c) => c?.IsAlive ?? false).ToList();
//         foreach (Creature item in enumerable)
//         {
//             await OstyCmd.Summon(choiceContext, item.Player, DynamicVars.Summon.BaseValue, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LegionOfBone;

impl Hooks<CardUid> for LegionOfBone {}

// Multiplayer only (`MultiplayerConstraint`).
impl CardBehavior for LegionOfBone {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // MP: `CombatState.PlayerCreatures.Where(c => c.IsAlive)`; each living player summons its own Osty
        let creatures: Vec<CreatureId> = cx.player_creatures().into_iter().filter(|&c| cx.is_alive(c)).collect();
        for item in creatures {
            let player = cx.player_of(item).expect("item.Player");
            OstyCmd::summon(cx, player, cx.card(me).var(Var::Summon), Some(ModelRef::Card(me)))?;
        }
        Ok(())
    }
}
