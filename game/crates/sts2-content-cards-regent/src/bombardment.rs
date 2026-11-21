// PORT-STATUS: done
//! `Bombardment` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Bombardment.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEnteredEarly
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Bombardment : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(18m, ValueProp.Move));
//     public Bombardment()
//         : base(3, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(cardPlay.Target);
//         if (nCreature != null)
//         {
//             NLargeMagicMissileVfx nLargeMagicMissileVfx = NLargeMagicMissileVfx.Create(nCreature.GetBottomOfHitbox(), new Color("50b598"));
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(nLargeMagicMissileVfx);
//             await Cmd.Wait(nLargeMagicMissileVfx.WaitTime);
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     public override async Task AfterAutoPrePlayPhaseEnteredEarly(PlayerChoiceContext choiceContext, Player player)
//     {
//         CardPile? pile = Pile;
//         if (pile != null && pile.Type == PileType.Exhaust && player == Owner)
//         {
//             await CardCmd.AutoPlay(choiceContext, this, null);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(6m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct Bombardment;

hooks! { impl Hooks<CardUid> for Bombardment {
    fn after_auto_pre_play_phase_entered_early(&self, cx: &mut Cx, me: CardUid, player: PlayerId) -> R {
        // MP: `pile.Type == PileType.Exhaust && player == Owner`
        if cx.card(me).pile == PileType::Exhaust && player == cx.owner(me) {
            CardCmd::auto_play(cx, me, None, AutoPlayType::Default, false)?;
        }
        Ok(())
    }
}}

impl CardBehavior for Bombardment {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        Ok(())
    }
}
