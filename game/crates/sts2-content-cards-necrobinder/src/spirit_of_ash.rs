// PORT-STATUS: done
//! `SpiritOfAsh` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SpiritOfAsh.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SpiritOfAsh : CardModel
// {
//     private const string _blockOnExhaustKey = "BlockOnExhaust";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("BlockOnExhaust", 4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Ethereal),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public SpiritOfAsh()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SpiritOfAshPower>(choiceContext, Owner.Creature, DynamicVars["BlockOnExhaust"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["BlockOnExhaust"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpiritOfAsh;

impl Hooks<CardUid> for SpiritOfAsh {}

impl CardBehavior for SpiritOfAsh {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::SpiritOfAshPower, cx.owner_creature(me), cx.card(me).var(Var::BlockOnExhaust), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
