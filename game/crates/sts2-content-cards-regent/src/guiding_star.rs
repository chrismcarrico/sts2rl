// PORT-STATUS: done
//! `GuidingStar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GuidingStar.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GuidingStar : CardModel
// {
//     private const string _guidingStarSfx = "event:/sfx/characters/regent/regent_guiding_star";
//     public override int CanonicalStarCost => 2;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(12m, ValueProp.Move),
//         new CardsVar(2)
//     });
//     public GuidingStar()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(cardPlay.Target);
//         if (nCreature != null)
//         {
//             SfxCmd.Play("event:/sfx/characters/regent/regent_guiding_star");
//             NSmallMagicMissileVfx nSmallMagicMissileVfx = NSmallMagicMissileVfx.Create(nCreature.GetBottomOfHitbox(), new Color("50b598"));
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(nSmallMagicMissileVfx);
//             await Cmd.Wait(nSmallMagicMissileVfx.WaitTime);
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithNoAttackerAnim().FromCard(this)
//             .Targeting(cardPlay.Target)
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GuidingStar;

impl Hooks<CardUid> for GuidingStar {}

impl CardBehavior for GuidingStar {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
