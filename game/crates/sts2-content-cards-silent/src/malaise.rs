// PORT-STATUS: done
//! `Malaise` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Malaise.cs`
//
// Other overrides: TargetType, HasEnergyCostX, CanonicalKeywords, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Malaise : CardModel
// {
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override bool HasEnergyCostX => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<WeakPower>()
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Malaise()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         int powerAmount = ResolveEnergyXValue();
//         if (IsUpgraded)
//         {
//             powerAmount++;
//         }
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, cardPlay.Target, -powerAmount, Owner.Creature, this);
//         await PowerCmd.Apply<WeakPower>(choiceContext, cardPlay.Target, powerAmount, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Malaise;

impl Hooks<CardUid> for Malaise {}

impl CardBehavior for Malaise {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");

        let mut power_amount = card::resolve_energy_x_value(cx.g, me);
        if cx.card(me).is_upgraded() {
            power_amount += 1;
        }
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::StrengthPower, target, Dec::from_i32(-power_amount), Some(p), Some(me))?;
        PowerCmd::apply(cx, PowerId::WeakPower, target, Dec::from_i32(power_amount), Some(p), Some(me))?;
        Ok(())
    }
}
