// PORT-STATUS: done
//! `LeadingStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/LeadingStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class LeadingStrike : CardModel
// {
//     private const string _shivsKey = "Shivs";
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar("Shivs", 2),
//         new DamageVar(3m, ValueProp.Move)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public LeadingStrike()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         for (int i = 0; i < DynamicVars["Shivs"].IntValue; i++)
//         {
//             await Shiv.CreateInHand(Owner, CombatState);
//             await Cmd.Wait(0.25f);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LeadingStrike;

impl Hooks<CardUid> for LeadingStrike {}

impl CardBehavior for LeadingStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        for _ in 0..cx.card(me).var_int(Var::Shivs) {
            shared::shiv::create_one_in_hand(cx, cx.owner(me))?;
        }
        Ok(())
    }
}
