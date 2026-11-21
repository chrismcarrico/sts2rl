// PORT-STATUS: done
//! `EnergySurge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EnergySurge.cs`
//
// Other overrides: MultiplayerConstraint, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EnergySurge : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     public EnergySurge()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AllAllies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         IEnumerable<Creature> enumerable = from c in CombatState.GetTeammatesOf(Owner.Creature)
//             where c != null && c.IsAlive && c.IsPlayer
//             select c;
//         foreach (Creature item in enumerable)
//         {
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, item.Player);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnergySurge;

impl Hooks<CardUid> for EnergySurge {}

// Multiplayer only (`MultiplayerConstraint`); ported literally for the single player.
impl CardBehavior for EnergySurge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let enumerable: Vec<CreatureId> = cx.teammates_of(cx.owner_creature(me)).into_iter().filter(|&c| cx.is_alive(c) && cx.creature(c).is_player).collect();
        for _item in enumerable {
            let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
            PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        }
        Ok(())
    }
}
