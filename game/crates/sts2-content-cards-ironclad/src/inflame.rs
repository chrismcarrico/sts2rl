// PORT-STATUS: done
//! `Inflame` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Inflame.cs`
//
// Other overrides: ExtraRunAssetPaths, OnPlay, OnEnqueuePlayVfx, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Inflame : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     public Inflame()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NPowerUpVfx.CreateNormal(Owner.Creature);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars["StrengthPower"].BaseValue, Owner.Creature, this);
//     }
//     public override async Task OnEnqueuePlayVfx(Creature? target)
//     {
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NGroundFireVfx.Create(Owner.Creature));
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StrengthPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Inflame;

impl Hooks<CardUid> for Inflame {}

impl CardBehavior for Inflame {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let pc = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::StrengthPower, pc, cx.card(me).var(Var::StrengthPower), Some(pc), Some(me))?;
        Ok(())
    }
}
