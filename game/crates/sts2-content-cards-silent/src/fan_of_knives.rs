// PORT-STATUS: done
//! `FanOfKnives` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FanOfKnives.cs`
//
// Other overrides: ExtraRunAssetPaths, OnPlay, OnEnqueuePlayVfx, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FanOfKnives : CardModel
// {
//     private const string _shivsKey = "Shivs";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar("Shivs", 4));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     protected override IEnumerable<string> ExtraRunAssetPaths => NFanOfKnivesVfx.AssetPaths;
//     public FanOfKnives()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<FanOfKnivesPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         for (int i = 0; i < DynamicVars["Shivs"].IntValue; i++)
//         {
//             await Shiv.CreateInHand(Owner, CombatState);
//             await Cmd.CustomScaledWait(0.1f, 0.2f);
//         }
//     }
//     public override async Task OnEnqueuePlayVfx(Creature? target)
//     {
//         Owner.Creature.GetBackVfxContainer()?.AddChildSafely(NFanOfKnivesVfx.Create(Owner.Creature));
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Shivs"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FanOfKnives;

impl Hooks<CardUid> for FanOfKnives {}

impl CardBehavior for FanOfKnives {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::FanOfKnivesPower, p, Dec::from_i32(1), Some(p), Some(me))?;
        for _ in 0..cx.card(me).var_int(Var::Shivs) {
            shared::shiv::create_one_in_hand(cx, cx.owner(me))?;
        }
        Ok(())
    }
}
