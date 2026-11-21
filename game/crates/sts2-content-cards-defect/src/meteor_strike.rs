// PORT-STATUS: done
//! `MeteorStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MeteorStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MeteorStrike : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(24m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<PlasmaOrb>()
//     });
//     public MeteorStrike()
//         : base(5, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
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
//             .WithHitFx(null, null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         for (int i = 0; i < 3; i++)
//         {
//             await OrbCmd.Channel<PlasmaOrb>(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(6m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MeteorStrike;

impl Hooks<CardUid> for MeteorStrike {}

impl CardBehavior for MeteorStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        for _ in 0..3 {
            OrbCmd::channel(cx, cx.owner(me), OrbId::PlasmaOrb)?;
        }
        Ok(())
    }
}
